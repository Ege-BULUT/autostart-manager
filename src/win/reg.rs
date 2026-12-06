//! Registry reads and writes, always in the 64-bit view.

use std::io;

use winreg::enums::{
    HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE, KEY_READ, KEY_SET_VALUE, KEY_WOW64_64KEY, REG_BINARY, REG_DWORD, REG_EXPAND_SZ, REG_SZ,
};
use winreg::{RegKey, RegValue};

use crate::model::{Hive, RegPath};

fn root(h: Hive) -> RegKey {
    RegKey::predef(match h {
        Hive::CurrentUser => HKEY_CURRENT_USER,
        Hive::LocalMachine => HKEY_LOCAL_MACHINE,
    })
}

pub fn open(p: &RegPath) -> io::Result<RegKey> {
    root(p.hive).open_subkey_with_flags(&p.path, KEY_READ | KEY_WOW64_64KEY)
}

pub fn open_write(p: &RegPath) -> io::Result<RegKey> {
    root(p.hive).open_subkey_with_flags(&p.path, KEY_READ | KEY_SET_VALUE | KEY_WOW64_64KEY)
}

pub fn create(p: &RegPath) -> io::Result<RegKey> {
    let (k, _) = root(p.hive).create_subkey_with_flags(&p.path, KEY_READ | KEY_SET_VALUE | KEY_WOW64_64KEY)?;
    Ok(k)
}

/// A value's text, for string types (unexpanded).
pub fn value_text(v: &RegValue) -> Option<String> {
    match v.vtype {
        REG_SZ | REG_EXPAND_SZ => {
            let units: Vec<u16> = v.bytes.chunks_exact(2).map(|c| u16::from_le_bytes([c[0], c[1]])).collect();
            Some(super::from_wide(&units))
        }
        _ => None,
    }
}

/// Every named string value in a key: (name, text).
pub fn string_values(p: &RegPath) -> Vec<(String, String)> {
    let Ok(k) = open(p) else { return Vec::new() };
    k.enum_values()
        .filter_map(Result::ok)
        .filter(|(n, _)| !n.is_empty())
        .filter_map(|(n, v)| value_text(&v).map(|t| (n, t)))
        .collect()
}

pub fn subkeys(p: &RegPath) -> Vec<String> {
    let Ok(k) = open(p) else { return Vec::new() };
    k.enum_keys().filter_map(Result::ok).collect()
}

pub fn get_dword(p: &RegPath, name: &str) -> Option<u32> {
    open(p).ok()?.get_value::<u32, _>(name).ok()
}

pub fn get_string(p: &RegPath, name: &str) -> Option<String> {
    let v = open(p).ok()?.get_raw_value(name).ok()?;
    value_text(&v)
}

pub fn get_binary(p: &RegPath, name: &str) -> Option<Vec<u8>> {
    let v = open(p).ok()?.get_raw_value(name).ok()?;
    (v.vtype == REG_BINARY).then_some(v.bytes)
}

pub fn set_binary(p: &RegPath, name: &str, bytes: Vec<u8>) -> io::Result<()> {
    create(p)?.set_raw_value(name, &RegValue { bytes, vtype: REG_BINARY })
}

pub fn set_dword(p: &RegPath, name: &str, v: u32) -> io::Result<()> {
    create(p)?.set_raw_value(name, &RegValue { bytes: v.to_le_bytes().to_vec(), vtype: REG_DWORD })
}

pub fn set_string(p: &RegPath, name: &str, v: &str) -> io::Result<()> {
    create(p)?.set_value(name, &v.to_owned())
}

pub fn delete_value(p: &RegPath, name: &str) -> io::Result<()> {
    open_write(p)?.delete_value(name)
}

/// Moves `name` from `from` to `to`, keeping its type and bytes exactly.
pub fn move_value(from: &RegPath, to: &RegPath, name: &str) -> io::Result<()> {
    let v = open(from)?.get_raw_value(name)?;
    create(to)?.set_raw_value(name, &v)?;
    open_write(from)?.delete_value(name)
}
