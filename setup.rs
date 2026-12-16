#![cfg_attr(not(test), windows_subsystem = "windows")]
use std::{
    env, fs, io,
    io::Write,
    path::{Path, PathBuf},
    time::SystemTime,
};

const ID: &str = "ym-plus-studio";
const DATA: [(&str, &[u8]); 4] = [
    (
        "metadata.json",
        include_bytes!("build/ym-plus-studio/metadata.json"),
    ),
    (
        "script.js",
        include_bytes!("build/ym-plus-studio/script.js"),
    ),
    ("NOTICE.txt", include_bytes!("NOTICE.txt")),
    (
        "script.css",
        include_bytes!("build/ym-plus-studio/script.css"),
    ),
];
const PREVIEW: &[u8] = include_bytes!("build/YM-Studio.html");
fn other(s: &str) -> io::Error {
    io::Error::other(s)
}
fn stamp() -> u128 {
    SystemTime::now()
        .duration_since(SystemTime::UNIX_EPOCH)
        .unwrap_or_default()
        .as_nanos()
}
fn put(p: &Path, data: &[u8]) -> io::Result<()> {
    let mut f = fs::OpenOptions::new()
        .create_new(true)
        .write(true)
        .open(p)?;
    f.write_all(data)?;
    f.sync_all()?;
    drop(f);
    if fs::read(p)? != data {
        return Err(other("Не удалось проверить сохранённые данные"));
    }
    Ok(())
}
fn check(dir: &Path) -> io::Result<()> {
    if fs::symlink_metadata(dir)?.file_type().is_symlink() || !dir.is_dir() {
        return Err(other("Ожидалась обычная папка"));
    }
    Ok(())
}
fn archive(root: &Path) -> io::Result<PathBuf> {
    let dir = root.join(ID);
    check(&dir)?;
    let meta = fs::read(dir.join("metadata.json"))?;
    if meta != DATA[0].1
        && meta != include_bytes!("legacy.json")
        && meta != include_bytes!("v020.json")
        && meta != include_bytes!("v021.json")
    {
        return Err(other("Обнаружена другая версия или изменённый манифест. Сохрани её отдельно перед установкой."));
    }
    let target = root
        .parent()
        .ok_or_else(|| other("Неверная папка"))?
        .join(format!("YMPlus-backup-{}", stamp()));
    fs::rename(dir, &target)?;
    Ok(target)
}
fn install(root: &Path) -> io::Result<Option<PathBuf>> {
    check(root)?;
    let dir = root.join(ID);
    let temp = root
        .parent()
        .ok_or_else(|| other("Неверная папка"))?
        .join(format!("YMPlus-stage-{}", stamp()));
    fs::create_dir(&temp)?;
    for (file, bytes) in DATA {
        put(&temp.join(file), bytes)?
    }
    let old = if dir.try_exists()? {
        Some(archive(root)?)
    } else {
        None
    };
    if let Err(e) = fs::rename(&temp, &dir) {
        if let Some(ref backup) = old {
            fs::rename(backup, dir)?
        }
        return Err(e);
    }
    Ok(old)
}
#[link(name = "user32")]
unsafe extern "system" {
    fn MessageBoxW(hwnd: usize, text: *const u16, title: *const u16, flags: u32) -> i32;
}
fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain([0]).collect()
}
fn dialog(msg: &str, flags: u32) -> i32 {
    unsafe {
        MessageBoxW(
            0,
            wide(msg).as_ptr(),
            wide("YM+ Студия  •  0.3.0").as_ptr(),
            flags,
        )
    }
}
mod packages;
mod wizard;
use packages::*;
use wizard::{ask, status};

fn local() -> io::Result<PathBuf> {
    env::var_os("LOCALAPPDATA")
        .map(PathBuf::from)
        .filter(|p| p.is_absolute())
        .ok_or_else(|| other("Нет LOCALAPPDATA"))
}
fn system() -> io::Result<PathBuf> {
    env::var_os("WINDIR")
        .map(PathBuf::from)
        .filter(|p| p.is_absolute())
        .ok_or_else(|| other("Нет WINDIR"))
}
fn addons() -> io::Result<PathBuf> {
    let appdata = PathBuf::from(env::var_os("APPDATA").ok_or_else(|| other("Нет APPDATA"))?);
    let root = env::var_os("PULSESYNC_ADDONS_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|| appdata.join("PulseSync").join("addons"));
    if !root.is_absolute() || root.parent().is_none() {
        return Err(other("Путь к аддонам должен быть абсолютным"));
    }
    Ok(root)
}
fn pulse_active() -> bool {
    running(&["PulseSync.exe", "pulsesync-app.exe", "pulsesync-client.exe"])
}
fn cache() -> io::Result<PathBuf> {
    Ok(local()?.join("YMPlus").join("downloads").join("0.3.0"))
}
fn open(path: &Path) -> io::Result<()> {
    std::process::Command::new(system()?.join("explorer.exe"))
        .arg(path)
        .spawn()?;
    Ok(())
}
fn action(win: isize, id: usize) -> io::Result<()> {
    match id {
        3 | 5 => {
            let dir = local()?.join("YMPlus").join("0.3.0");
            fs::create_dir_all(&dir)?;
            let (name, bytes): (&str, &[u8]) = if id == 3 {
                ("YM-Studio.html", PREVIEW)
            } else {
                ("NOTICE.txt", include_bytes!("NOTICE.txt"))
            };
            let mut path = dir.join(name);
            if path.try_exists()? && fs::read(&path)? != bytes {
                path = dir.join(format!("{}-{}", stamp(), name))
            }
            if !path.try_exists()? {
                put(&path, bytes)?
            }
            open(&path)
        }
        4 => {
            let root = addons()?;
            if !root.join(ID).exists() {
                status(win, "Редактор ещё не установлен.");
                return Ok(());
            }
            check(&root)?;
            if ask(win,"Убрать YM+ из PulseSync и сохранить папку аддона в резервной копии? Другие программы останутся на месте."){
     let path=archive(&root)?;
     dialog(&format!("Перезапусти PulseSync. Резервная копия сохранена в {}",path.display()),0x40);
     status(win,"Редактор убран из папки аддонов.")
   }
            Ok(())
        }
        6 => {
            let dir = cache()?;
            fs::create_dir_all(&dir)?;
            open(&dir)
        }
        _ => Ok(()),
    }
}
fn apply(win: isize, [pulse, editor]: [bool; 2]) -> io::Result<String> {
    let mut summary = Vec::new();
    let download = if pulse {
        status(win, "Загрузка и проверка PulseSync…");
        Some(fetch(PULSE, &cache()?)?)
    } else {
        None
    };
    if editor {
        let root = addons()?;
        status(win, "Устанавливаю редактор…");
        fs::create_dir_all(&root)?;
        let backup = install(&root)?;
        summary.push(format!("YM+ установлен в {}.", root.join(ID).display()));
        if let Some(old) = backup {
            summary.push(format!("Предыдущая копия — {}", old.display()))
        }
    }
    if let Some(path) = download {
        status(win, "Загрузчик проверен. Ожидаю подтверждения запуска.");
        if pulse_active(){
      summary.push("PulseSync уже запущен. Загрузчик сохранён без запуска.".to_owned())
    }else if ask(win,&format!("Запустить {}? SHA-256 совпадает с релизом GitHub.\n\nЗаверши установку и выбери «Установить мод» в PulseSync.\n\nПри отказе проверенный файл останется здесь\n{}",PULSE.name,path.display())){
      launch(PULSE,&path)?;
      summary.push("Загрузчик запущен. Заверши установку в окне PulseSync.".to_owned());
    }else{summary.push("Загрузчик сохранён без запуска.".to_owned())}
    }
    if editor {
        summary.push("Включи «YM+ Студия» в PulseSync и перезапусти Яндекс Музыку. Открыть панель — Ctrl + Shift + E.".to_owned())
    }
    Ok(summary.join("\n\n"))
}
fn main() {
    if let Err(e) = wizard::run() {
        dialog(&format!("Ошибка запуска.\n{}", e), 0x10);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn full_cycle() {
        let base = env::temp_dir().join(format!("ymtest{}", stamp()));
        let root = base.join("addons");
        assert!(install(&root).is_err());
        fs::create_dir_all(&root).unwrap();
        assert!(install(&root).unwrap().is_none());
        for (file, data) in DATA {
            assert_eq!(fs::read(root.join(ID).join(file)).unwrap(), data)
        }
        let backup = install(&root).unwrap().unwrap();
        assert!(backup.join("script.js").is_file());
        archive(&root).unwrap();
        assert!(!root.join(ID).exists());
        fs::create_dir(root.join(ID)).unwrap();
        fs::write(root.join(ID).join("metadata.json"), "unrelated").unwrap();
        assert!(install(&root).is_err());
        assert_eq!(
            fs::read(root.join(ID).join("metadata.json")).unwrap(),
            b"unrelated"
        );
        fs::remove_dir_all(base).unwrap()
    }
}
