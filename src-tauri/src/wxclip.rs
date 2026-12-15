//! 企业微信/微信表情的私有剪贴板格式捕获与回放（Windows）。
//!
//! 表情消息复制时，剪贴板同时带 UnicodeText（如 `[微笑]`）与私有格式
//! `WeWork Message` / `WeChat_RichEdit_Format` / `CF_HDROP` 等。企业微信粘贴时
//! 依赖这些私有格式才会插入真正的表情；只写文本会变成字面量 `[微笑]`。
//!
//! 做法：复制表情时把私有格式原样抓下来存进历史（.wxclip），点击历史条目时
//! 先写文本，再把私有格式补写回剪贴板。

use std::io;
use std::path::Path;

#[derive(Clone, Debug)]
pub struct Fmt {
    pub id: u32,
    pub name: String,
    pub data: Vec<u8>,
}

/// 需要保留的私有格式名（另有 CF_HDROP = 15 单独按 id 匹配）
const WANT_NAMES: &[&str] = &[
    "WeWork Message",
    "WeChat_RichEdit_Format",
    "text/uri-list",
    "text/x-moz-url",
];
const CF_HDROP: u32 = 15;

#[cfg(windows)]
pub fn capture() -> Vec<Fmt> {
    use std::ptr;
    use windows_sys::Win32::Foundation::HGLOBAL;
    use windows_sys::Win32::System::DataExchange::{
        CloseClipboard, EnumClipboardFormats, GetClipboardData, GetClipboardFormatNameW,
        OpenClipboard,
    };
    use windows_sys::Win32::System::Memory::{GlobalLock, GlobalSize, GlobalUnlock};

    unsafe {
        let mut opened = false;
        for _ in 0..5 {
            if OpenClipboard(ptr::null_mut()) != 0 {
                opened = true;
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
        if !opened {
            return Vec::new();
        }
        let mut out = Vec::new();
        let mut fmt = 0u32;
        loop {
            fmt = EnumClipboardFormats(fmt);
            if fmt == 0 {
                break;
            }
            let mut name = String::new();
            if fmt >= 0xC000 {
                let mut buf = [0u16; 128];
                let n = GetClipboardFormatNameW(fmt, buf.as_mut_ptr(), buf.len() as i32);
                if n > 0 {
                    name = String::from_utf16_lossy(&buf[..n as usize]);
                }
            }
            let wanted = fmt == CF_HDROP || WANT_NAMES.contains(&name.as_str());
            if !wanted {
                continue;
            }
            let h = GetClipboardData(fmt);
            if h.is_null() {
                continue;
            }
            let hp = h as HGLOBAL;
            let size = GlobalSize(hp);
            if size == 0 {
                continue;
            }
            let p = GlobalLock(hp);
            if p.is_null() {
                continue;
            }
            let data = std::slice::from_raw_parts(p as *const u8, size).to_vec();
            GlobalUnlock(hp);
            out.push(Fmt {
                id: fmt,
                name,
                data,
            });
        }
        CloseClipboard();
        out
    }
}

#[cfg(not(windows))]
pub fn capture() -> Vec<Fmt> {
    Vec::new()
}

/// 在已写入文本的剪贴板上补写私有格式（不 EmptyClipboard，保留文本）。
#[cfg(windows)]
pub fn apply(fmts: &[Fmt]) -> bool {
    use std::ptr;
    use windows_sys::Win32::Foundation::GlobalFree;
    use windows_sys::Win32::System::DataExchange::{
        CloseClipboard, OpenClipboard, RegisterClipboardFormatW, SetClipboardData,
    };
    use windows_sys::Win32::System::Memory::{
        GlobalAlloc, GlobalLock, GlobalUnlock, GMEM_MOVEABLE,
    };

    if fmts.is_empty() {
        return false;
    }
    unsafe {
        let mut opened = false;
        for _ in 0..5 {
            if OpenClipboard(ptr::null_mut()) != 0 {
                opened = true;
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
        if !opened {
            return false;
        }
        for f in fmts {
            if f.data.is_empty() {
                continue;
            }
            let fmt = if f.id >= 0xC000 && !f.name.is_empty() {
                let w: Vec<u16> = f.name.encode_utf16().chain(std::iter::once(0)).collect();
                RegisterClipboardFormatW(w.as_ptr())
            } else {
                f.id
            };
            if fmt == 0 {
                continue;
            }
            let h = GlobalAlloc(GMEM_MOVEABLE, f.data.len());
            if h.is_null() {
                continue;
            }
            let p = GlobalLock(h);
            if p.is_null() {
                GlobalFree(h);
                continue;
            }
            std::ptr::copy_nonoverlapping(f.data.as_ptr(), p as *mut u8, f.data.len());
            GlobalUnlock(h);
            if SetClipboardData(fmt, h).is_null() {
                GlobalFree(h);
            }
        }
        CloseClipboard();
        true
    }
}

#[cfg(not(windows))]
pub fn apply(_fmts: &[Fmt]) -> bool {
    false
}

/// 落盘为紧凑二进制：u32 条数 + 每条 (u32 id, u32 名称长度, 名称 UTF-8, u32 数据长度, 数据)
pub fn save(path: &Path, fmts: &[Fmt]) -> io::Result<()> {
    let mut buf = Vec::new();
    buf.extend_from_slice(&(fmts.len() as u32).to_le_bytes());
    for f in fmts {
        buf.extend_from_slice(&f.id.to_le_bytes());
        let nb = f.name.as_bytes();
        buf.extend_from_slice(&(nb.len() as u32).to_le_bytes());
        buf.extend_from_slice(nb);
        buf.extend_from_slice(&(f.data.len() as u32).to_le_bytes());
        buf.extend_from_slice(&f.data);
    }
    std::fs::write(path, buf)
}

pub fn load(path: &Path) -> io::Result<Vec<Fmt>> {
    let b = std::fs::read(path)?;
    let mut pos = 0usize;
    let rd_u32 = |pos: &mut usize| -> io::Result<u32> {
        if *pos + 4 > b.len() {
            return Err(io::Error::new(io::ErrorKind::UnexpectedEof, "wxclip eof"));
        }
        let v = u32::from_le_bytes([b[*pos], b[*pos + 1], b[*pos + 2], b[*pos + 3]]);
        *pos += 4;
        Ok(v)
    };
    let n = rd_u32(&mut pos)? as usize;
    if n > 64 {
        return Err(io::Error::new(io::ErrorKind::InvalidData, "wxclip too many"));
    }
    let mut out = Vec::with_capacity(n);
    for _ in 0..n {
        let id = rd_u32(&mut pos)?;
        let nl = rd_u32(&mut pos)? as usize;
        if pos + nl > b.len() {
            return Err(io::Error::new(io::ErrorKind::UnexpectedEof, "wxclip name eof"));
        }
        let name = String::from_utf8_lossy(&b[pos..pos + nl]).to_string();
        pos += nl;
        let dl = rd_u32(&mut pos)? as usize;
        if pos + dl > b.len() {
            return Err(io::Error::new(io::ErrorKind::UnexpectedEof, "wxclip data eof"));
        }
        let data = b[pos..pos + dl].to_vec();
        pos += dl;
        out.push(Fmt { id, name, data });
    }
    Ok(out)
}
