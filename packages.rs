use super::*;
use std::os::windows::process::CommandExt;
use std::process::Command;

#[derive(Clone, Copy)]
pub struct Package {
    pub name: &'static str,
    pub file: &'static str,
    pub url: &'static str,
    pub size: u64,
    pub sha: &'static str,
}

pub const PULSE:Package=Package{
    name:"PulseSync Bootstrapper 0.3.48",
    file:"pulsesync-bootstrapper-0.3.48-win32-x64.exe",
    url:"https://github.com/PulseSync-LLC/PulseSync-client/releases/download/3.1.1-beta/pulsesync-bootstrapper-0.3.48-win32-x64.exe",
    size:2787160,
    sha:"f4933de8151c227c286c40ccf299650c70ee173b3ad921395848c639a1204af7",
};

#[link(name = "bcrypt")]
unsafe extern "system" {
    fn BCryptOpenAlgorithmProvider(
        handle: *mut usize,
        name: *const u16,
        implementation: *const u16,
        options: u32,
    ) -> i32;
    fn BCryptHash(
        handle: usize,
        secret: *const u8,
        len: u32,
        input: *const u8,
        size: u32,
        output: *mut u8,
        olen: u32,
    ) -> i32;
    fn BCryptCloseAlgorithmProvider(handle: usize, flags: u32) -> i32;
}
fn sha256(bytes: &[u8]) -> io::Result<String> {
    let mut digest = [0u8; 32];
    let mut h = 0;
    let n = u32::try_from(bytes.len()).map_err(|_| other("Слишком большой файл"))?;
    unsafe {
        if BCryptOpenAlgorithmProvider(&mut h, wide("SHA256").as_ptr(), std::ptr::null(), 0) != 0 {
            return Err(other("SHA-256 недоступен"));
        }
        let code = BCryptHash(
            h,
            std::ptr::null(),
            0,
            bytes.as_ptr(),
            n,
            digest.as_mut_ptr(),
            32,
        );
        BCryptCloseAlgorithmProvider(h, 0);
        if code != 0 {
            return Err(other("Ошибка вычисления SHA-256"));
        }
    }
    Ok(digest.iter().map(|b| format!("{b:02x}")).collect())
}
pub fn verify(pkg: Package, path: &Path) -> io::Result<()> {
    let meta = fs::symlink_metadata(path)?;
    if !meta.is_file() || meta.len() != pkg.size || sha256(&fs::read(path)?)? != pkg.sha {
        return Err(other(&format!(
            "Не совпадает размер или SHA-256 файла {}. Запуск отменён.",
            pkg.file
        )));
    }
    Ok(())
}
pub fn fetch(pkg: Package, dir: &Path) -> io::Result<PathBuf> {
    fs::create_dir_all(dir)?;
    check(dir)?;
    let target = dir.join(pkg.file);
    if target.try_exists()? {
        verify(pkg, &target)?;
        return Ok(target);
    }
    let temp = dir.join(format!("transfer-{}.part", stamp()));
    let curl = system()?.join("System32").join("curl.exe");
    let urls = [
        pkg.url,
        "https://api.github.com/repos/PulseSync-LLC/PulseSync-client/releases/assets/775262885",
    ];
    for (i, url) in urls.iter().enumerate() {
        let result = Command::new(&curl)
            .args([
                "--disable",
                "--proto",
                "=https",
                "--proto-redir",
                "=https",
                "--fail",
                "--silent",
                "--show-error",
                "--location",
                "--max-redirs",
                "6",
                "--header",
                "Accept: application/octet-stream",
                "--connect-timeout",
                "15",
                "--speed-limit",
                "1024",
                "--speed-time",
                "30",
                "--max-time",
                "240",
                "--max-filesize",
                &pkg.size.to_string(),
                "--output",
            ])
            .arg(&temp)
            .arg(url)
            .creation_flags(0x08000000)
            .output()?;
        if result.status.success() {
            break;
        }
        let _ = fs::remove_file(&temp);
        if i == 1 {
            return Err(other(&format!(
                "Не удалось получить {} с GitHub. Проверь соединение и повтори. Код curl {}.",
                pkg.name,
                result.status.code().unwrap_or(-1)
            )));
        }
    }
    if let Err(e) = verify(pkg, &temp) {
        let _ = fs::remove_file(&temp);
        return Err(e);
    }
    if target.try_exists()? {
        let _ = fs::remove_file(&temp);
        verify(pkg, &target)?
    } else {
        fs::rename(&temp, &target)?
    }
    Ok(target)
}
pub fn launch(pkg: Package, path: &Path) -> io::Result<()> {
    verify(pkg, path)?;
    Command::new(path)
        .current_dir(path.parent().ok_or_else(|| other("Ошибка пути"))?)
        .spawn()?;
    Ok(())
}
#[repr(C)]
struct ProcessEntry {
    size: u32,
    usage: u32,
    pid: u32,
    heap: usize,
    module: u32,
    threads: u32,
    parent: u32,
    priority: i32,
    flags: u32,
    exe: [u16; 260],
}
#[link(name = "kernel32")]
unsafe extern "system" {
    fn CreateToolhelp32Snapshot(flags: u32, pid: u32) -> isize;
    fn Process32FirstW(h: isize, entry: *mut ProcessEntry) -> i32;
    fn Process32NextW(h: isize, entry: *mut ProcessEntry) -> i32;
    fn CloseHandle(h: isize) -> i32;
}
pub fn running(names: &[&str]) -> bool {
    unsafe {
        let h = CreateToolhelp32Snapshot(2, 0);
        if h == -1 {
            return false;
        }
        let mut entry: ProcessEntry = std::mem::zeroed();
        entry.size = std::mem::size_of::<ProcessEntry>() as u32;
        let mut ok = Process32FirstW(h, &mut entry);
        while ok != 0 {
            let n = entry.exe.iter().position(|&x| x == 0).unwrap_or(260);
            let name = String::from_utf16_lossy(&entry.exe[..n]);
            if names.iter().any(|s| s.eq_ignore_ascii_case(&name)) {
                break;
            }
            ok = Process32NextW(h, &mut entry);
        }
        CloseHandle(h);
        ok != 0
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn hash_and_corruption() {
        assert_eq!(
            sha256(b"abc").unwrap(),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
        let dir = env::temp_dir().join(format!("ym-corrupt-{}", stamp()));
        fs::create_dir(&dir).unwrap();
        let path = dir.join(PULSE.file);
        fs::write(&path, vec![0u8; PULSE.size as usize]).unwrap();
        assert!(fetch(PULSE, &dir).is_err());
        fs::remove_dir_all(dir).unwrap();
    }
    #[test]
    fn detects_self() {
        let me = env::current_exe().unwrap();
        assert!(running(&[me.file_name().unwrap().to_str().unwrap()]))
    }
    #[test]
    #[ignore]
    fn official_files() {
        let dir = PathBuf::from("verify");
        verify(PULSE, &dir.join(PULSE.file)).unwrap();
    }
    #[test]
    #[ignore]
    fn download_check() {
        fetch(PULSE, Path::new("network-test")).unwrap();
    }
}
