use super::*;
use std::ptr::null;
type H = isize;
#[repr(C)]
struct Class {
    style: u32,
    proc: unsafe extern "system" fn(H, u32, usize, isize) -> H,
    extra: i32,
    winextra: i32,
    instance: H,
    icon: H,
    cursor: H,
    bg: H,
    menu: *const u16,
    name: *const u16,
}
#[repr(C)]
struct Msg {
    hwnd: H,
    msg: u32,
    w: usize,
    l: isize,
    time: u32,
    x: i32,
    y: i32,
    private: u32,
}
#[link(name = "kernel32")]
unsafe extern "system" {
    fn GetModuleHandleW(s: *const u16) -> H;
}
#[link(name = "gdi32")]
unsafe extern "system" {
    fn CreateFontW(
        height: i32,
        width: i32,
        esc: i32,
        angle: i32,
        weight: i32,
        italic: u32,
        underline: u32,
        strike: u32,
        charset: u32,
        out: u32,
        clip: u32,
        quality: u32,
        pitch: u32,
        name: *const u16,
    ) -> H;
    fn DeleteObject(o: H) -> i32;
    fn SetTextColor(dc: H, col: u32) -> u32;
    fn SetBkMode(dc: H, m: i32) -> i32;
    fn CreateSolidBrush(color: u32) -> H;
}
#[link(name = "user32")]
unsafe extern "system" {
    fn SetProcessDPIAware() -> i32;
    fn GetDpiForSystem() -> u32;
    fn RegisterClassW(class: *const Class) -> u16;
    fn CreateWindowExW(
        ex: u32,
        cls: *const u16,
        title: *const u16,
        style: u32,
        x: i32,
        y: i32,
        w: i32,
        h: i32,
        parent: H,
        id: H,
        instance: H,
        param: *const u8,
    ) -> H;
    fn LoadCursorW(inst: H, name: *const u16) -> H;
    fn GetSystemMetrics(i: i32) -> i32;
    fn ShowWindow(win: H, n: i32) -> i32;
    fn GetMessageW(msg: *mut Msg, w: H, a: u32, b: u32) -> i32;
    fn TranslateMessage(msg: *const Msg) -> i32;
    fn DispatchMessageW(msg: *const Msg) -> H;
    fn IsDialogMessageW(win: H, msg: *mut Msg) -> i32;
    fn SendMessageW(win: H, msg: u32, w: usize, l: H) -> H;
    fn PostMessageW(win: H, msg: u32, w: usize, l: H) -> i32;
    fn PostQuitMessage(n: i32);
    fn GetDlgItem(win: H, id: i32) -> H;
    fn GetDlgCtrlID(win: H) -> i32;
    fn EnableWindow(win: H, enabled: i32) -> i32;
    fn IsWindowEnabled(win: H) -> i32;
    fn SetWindowTextW(win: H, msg: *const u16) -> i32;
    fn DefWindowProcW(win: H, msg: u32, w: usize, l: H) -> H;
    fn SetFocus(win: H) -> H;
    fn GetClassLongPtrW(win: H, i: i32) -> usize;
    fn DestroyWindow(win: H) -> i32;
}
pub fn ask(win: H, msg: &str) -> bool {
    unsafe {
        MessageBoxW(
            win as usize,
            wide(msg).as_ptr(),
            wide("YM+   /   Подтверждение").as_ptr(),
            0x124,
        ) == 6
    }
}
fn show(win: H, msg: &str, err: bool) {
    unsafe {
        MessageBoxW(
            win as usize,
            wide(msg).as_ptr(),
            wide("YM+   /   Установка").as_ptr(),
            if err { 0x10 } else { 0x40 },
        );
    }
}
pub fn status(win: H, s: &str) {
    unsafe {
        SetWindowTextW(GetDlgItem(win, 40), wide(s).as_ptr());
    }
}
unsafe extern "system" fn proc(win: H, msg: u32, w: usize, l: H) -> H {
    unsafe {
        let item = |id| GetDlgItem(win, id);
        let busy = || IsWindowEnabled(item(1)) == 0;
        let toggle = |yes: i32| {
            for i in [1, 3, 4, 5, 6, 10, 11] {
                EnableWindow(item(i), yes);
            }
        };
        match msg {
            0x138 | 0x135 => {
                SetBkMode(w as H, 1);
                SetTextColor(
                    w as H,
                    match GetDlgCtrlID(l) {
                        20 | 40 => 0xd6f7a5,
                        21 | 30 | 31 | 32 => 0xcdc6bf,
                        _ => 0xffffff,
                    },
                );
                GetClassLongPtrW(win, -10) as H
            }
            0x111 => {
                let id = w & 0xffff;
                if busy() {
                    return 0;
                }
                match id {
                    1 => {
                        let picked = |id| SendMessageW(item(id), 0xf0, 0, 0) == 1;
                        let plan = [picked(10), picked(11)];
                        if !plan.contains(&true) {
                            status(win, "Выбери хотя бы один компонент.");
                            return 0;
                        }
                        toggle(0);
                        std::thread::spawn(move || {
                            let r = super::apply(win, plan);
                            let err = r.is_err();
                            let text=r.unwrap_or_else(|e|format!("Установка прервана.\n{e}\n\nУже выполненные шаги сохранены. Повтори нужный шаг."));
                            status(
                                win,
                                if err {
                                    "Ошибка. Проверь сообщение и повтори."
                                } else {
                                    "Готово. См. инструкции в окне результата."
                                },
                            );
                            show(win, &text, err);
                            PostMessageW(win, 0x8001, 0, 0);
                        });
                    }
                    2 => {
                        DestroyWindow(win);
                    }
                    3..=6 => {
                        if let Err(e) = super::action(win, id) {
                            show(win, &e.to_string(), true)
                        }
                    }
                    _ => (),
                }
                0
            }
            0x8001 => {
                toggle(1);
                0
            }
            0x10 if busy() => {
                status(win, "Дождись завершения текущего шага.");
                0
            }
            2 => {
                PostQuitMessage(0);
                0
            }
            _ => DefWindowProcW(win, msg, w, l),
        }
    }
}
pub fn run() -> io::Result<()> {
    unsafe {
        SetProcessDPIAware();
        let dpi = GetDpiForSystem().max(96) as i32;
        let factor = (dpi as f64 / 96.)
            .min((GetSystemMetrics(0) - 24) as f64 / 600.)
            .min((GetSystemMetrics(1) - 56) as f64 / 488.);
        let d = |x: i32| (x as f64 * factor).round() as i32;
        let class = wide("YMPlusInstallerV2");
        let instance = GetModuleHandleW(null());
        let brush = CreateSolidBrush(0x201916);
        let reg = Class {
            style: 3,
            proc,
            extra: 0,
            winextra: 0,
            instance,
            icon: 0,
            cursor: LoadCursorW(0, 32512 as *const u16),
            bg: brush,
            menu: null(),
            name: class.as_ptr(),
        };
        if RegisterClassW(&reg) == 0 {
            return Err(io::Error::last_os_error());
        }
        let width = d(600);
        let height = d(488);
        let win = CreateWindowExW(
            0,
            class.as_ptr(),
            wide("YM+   •   Установка   /   0.3.0").as_ptr(),
            0x00ca0000,
            (GetSystemMetrics(0) - width) / 2,
            (GetSystemMetrics(1) - height) / 2,
            width,
            height,
            0,
            0,
            instance,
            null(),
        );
        if win == 0 {
            return Err(io::Error::last_os_error());
        }
        let font = |h, b| {
            CreateFontW(
                -d(h),
                0,
                0,
                0,
                b,
                0,
                0,
                0,
                1,
                0,
                0,
                5,
                0,
                wide("Segoe UI").as_ptr(),
            )
        };
        let regular = font(16, 400);
        let small = font(14, 400);
        let bold = font(17, 600);
        let title = font(30, 700);
        let add = |id: i32, label: &str, x, y, w, h, ft| {
            let class = if id < 20 { "BUTTON" } else { "STATIC" };
            let extra = if id < 10 {
                0x10000 + if id == 1 { 1 } else { 0 }
            } else if id < 20 {
                0x10003
            } else {
                0x80
            };
            let c = CreateWindowExW(
                0,
                wide(class).as_ptr(),
                wide(label).as_ptr(),
                0x50000000 | extra,
                d(x),
                d(y),
                d(w),
                d(h),
                win,
                id as H,
                instance,
                null(),
            );
            SendMessageW(c, 0x30, ft as usize, 1);
            c
        };
        let pulse = pulse_active()
            || local()?.join("Programs/PulseSync/PulseSync.exe").is_file()
            || fs::read_dir(addons()?).is_ok_and(|mut list| {
                list.any(|e| {
                    e.is_ok_and(|f| f.file_name() != ID && f.path().join("metadata.json").is_file())
                })
            });
        let ym = running(&["Яндекс Музыка.exe", "Yandex Music.exe"])
            || local()?
                .join("Programs/YandexMusic/resources/app.asar")
                .is_file();
        add(20, "YM+   Студия", 26, 18, 520, 45, title);
        add(
            21,
            if ym {
                "Яндекс Музыка обнаружена    /    Windows x64"
            } else {
                "Яндекс Музыка не найдена в стандартной папке."
            },
            28,
            66,
            535,
            26,
            regular,
        );
        let components = [
            (
                "PulseSync   /   загрузчик 0.3.48",
                if pulse {
                    "Обнаружен PulseSync или его аддоны. Загрузка по выбору."
                } else {
                    "Откроется официальный мастер. В PulseSync установи мод."
                },
                !pulse,
            ),
            (
                "YM+ Design Studio   /   0.3.0",
                "Медиатека, тексты, темы и вертикальный режим. Копия при замене.",
                true,
            ),
        ];
        for (i, (name, note, checked)) in components.iter().enumerate() {
            let y = 110 + i as i32 * 77;
            let c = add(10 + i as i32, name, 28, y, 530, 27, bold);
            SendMessageW(c, 0xf1, *checked as usize, 0);
            add(30 + i as i32, note, 48, y + 28, 502, 41, small);
        }
        add(
            40,
            "Загрузка с GitHub по HTTPS. Проверка SHA-256 перед запуском.",
            28,
            274,
            525,
            48,
            regular,
        );
        add(5, "Лицензии", 28, 330, 116, 32, small);
        add(6, "Папка загрузок", 154, 330, 157, 32, small);
        add(4, "Убрать редактор", 321, 330, 220, 32, small);
        add(3, "Открыть без установки", 28, 382, 189, 44, small);
        let go = add(1, "Установить выбранное", 228, 382, 313, 44, bold);
        if cfg!(test) {
            for i in [1, 3, 4, 5, 6, 10, 11, 20, 21, 30, 31, 40] {
                assert_ne!(GetDlgItem(win, i), 0)
            }
            assert_eq!(SendMessageW(GetDlgItem(win, 11), 0xf0, 0, 0), 1);
            DestroyWindow(win);
        } else {
            ShowWindow(win, 5);
            SetFocus(go);
        }
        let mut msg: Msg = std::mem::zeroed();
        while GetMessageW(&mut msg, 0, 0, 0) > 0 {
            if IsDialogMessageW(win, &mut msg) == 0 {
                TranslateMessage(&msg);
                DispatchMessageW(&msg);
            }
        }
        for obj in [regular, small, bold, title] {
            DeleteObject(obj);
        }
        Ok(())
    }
}
#[test]
fn create_controls_without_installing() {
    run().unwrap()
}
