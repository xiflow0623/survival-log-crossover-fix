// 替身：以原名 "Vuplex WebView.vuplex" 放在游戏里，真身改名为 "Vuplex WebView.vuplex.real"。
// 被游戏启动时，把同样的参数原样转给真身，末尾追加 --vx-accelerated-paint-disabled=true（界面层改用 CPU 画）。
// 2026-12-04 溪。无标准库、只用 kernel32。
#![no_std]
#![no_main]
#![allow(non_snake_case, non_upper_case_globals)]
use core::ptr::{null, null_mut};

#[link(name = "kernel32", kind = "raw-dylib")]
extern "system" {
    fn GetCommandLineW() -> *const u16;
    fn GetModuleFileNameW(h: *mut u8, buf: *mut u16, n: u32) -> u32;
    fn GetStartupInfoW(si: *mut u8);
    fn CreateProcessW(app: *const u16, cmd: *mut u16, pa: *const u8, ta: *const u8, inherit: i32,
                      flags: u32, env: *const u8, cwd: *const u16, si: *mut u8, pi: *mut [usize; 3]) -> i32;
    fn WaitForSingleObject(h: usize, ms: u32) -> u32;
    fn GetExitCodeProcess(h: usize, code: *mut u32) -> i32;
    fn ExitProcess(code: u32) -> !;
    fn CreateJobObjectW(sa: *const u8, name: *const u16) -> usize;
    fn SetInformationJobObject(job: usize, class: u32, info: *const u8, len: u32) -> i32;
    fn AssignProcessToJobObject(job: usize, process: usize) -> i32;
}

#[panic_handler]
fn panic(_: &core::panic::PanicInfo) -> ! { unsafe { ExitProcess(101) } }
#[no_mangle] pub static _fltused: i32 = 0;
#[no_mangle] pub extern "C" fn __CxxFrameHandler3() {}   // 核心库里引用了异常处理入口；本程序 panic=abort，用不到，给个空的
#[no_mangle] pub unsafe extern "C" fn memcpy(d: *mut u8, s: *const u8, n: usize) -> *mut u8 { let mut i = 0; while i < n { *d.add(i) = *s.add(i); i += 1; } d }
#[no_mangle] pub unsafe extern "C" fn memmove(d: *mut u8, s: *const u8, n: usize) -> *mut u8 { if (d as usize) < (s as usize) { let mut i = 0; while i < n { *d.add(i) = *s.add(i); i += 1; } } else { let mut i = n; while i > 0 { i -= 1; *d.add(i) = *s.add(i); } } d }
#[no_mangle] pub unsafe extern "C" fn memset(d: *mut u8, c: i32, n: usize) -> *mut u8 { let mut i = 0; while i < n { *d.add(i) = c as u8; i += 1; } d }
#[no_mangle] pub unsafe extern "C" fn memcmp(a: *const u8, b: *const u8, n: usize) -> i32 { let mut i = 0; while i < n { let (x, y) = (*a.add(i), *b.add(i)); if x != y { return x as i32 - y as i32; } i += 1; } 0 }

const CAP: usize = 32760;
static mut REAL: [u16; 1100] = [0; 1100];
static mut CMD: [u16; CAP + 8] = [0; CAP + 8];
static mut SI: [u8; 128] = [0; 128];
static mut JOBINFO: [u8; 144] = [0; 144];

unsafe fn push(out: &mut usize, s: &[u8]) { for &c in s { if *out < CAP { CMD[*out] = c as u16; *out += 1; } } }

#[no_mangle]
pub unsafe extern "system" fn mainCRTStartup() -> ! {
    // 真身路径 = 自己的路径 + ".real"
    let n = GetModuleFileNameW(null_mut(), REAL.as_mut_ptr(), 1000) as usize;
    if n == 0 || n >= 1000 { ExitProcess(102); }
    for (i, &c) in b".real".iter().enumerate() { REAL[n + i] = c as u16; }
    REAL[n + 5] = 0;

    // 跳过原命令行的第一个参数（程序自己的路径）
    let mut p = GetCommandLineW();
    if *p == b'"' as u16 { p = p.add(1); while *p != 0 && *p != b'"' as u16 { p = p.add(1); } if *p != 0 { p = p.add(1); } }
    else { while *p != 0 && *p != b' ' as u16 && *p != b'\t' as u16 { p = p.add(1); } }

    // 新命令行： "真身路径" <原来的其余参数> --vx-accelerated-paint-disabled=true
    let mut o = 0usize;
    push(&mut o, b"\"");
    let mut i = 0; while REAL[i] != 0 && o < CAP { CMD[o] = REAL[i]; o += 1; i += 1; }
    push(&mut o, b"\"");
    while *p != 0 && o < CAP { CMD[o] = *p; o += 1; p = p.add(1); }
    push(&mut o, b" --vx-accelerated-paint-disabled=true");
    CMD[o] = 0;

    GetStartupInfoW(SI.as_mut_ptr());
    let mut pi: [usize; 3] = [0; 3];           // hProcess, hThread, (pid|tid)
    if CreateProcessW(REAL.as_ptr(), CMD.as_mut_ptr(), null(), null(), 1, 0, null(), null(), SI.as_mut_ptr(), &mut pi) == 0 {
        ExitProcess(103);
    }
    // 替身被杀时把真身一起带走（尽力而为，失败不管）
    let job = CreateJobObjectW(null(), null());
    if job != 0 {
        JOBINFO[16] = 0x00; JOBINFO[17] = 0x20;   // LimitFlags = JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE (0x2000)
        if SetInformationJobObject(job, 9, JOBINFO.as_ptr(), 144) != 0 { AssignProcessToJobObject(job, pi[0]); }
    }
    WaitForSingleObject(pi[0], 0xFFFF_FFFF);
    let mut code: u32 = 0;
    GetExitCodeProcess(pi[0], &mut code);
    ExitProcess(code)
}
