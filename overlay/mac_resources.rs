//! Raise only this viewer's soft descriptor limit before any worker starts.
//! Finder-launched apps otherwise inherit 256 and exhaust it loading assets.
pub(crate) fn prepare() {
    #[cfg(target_os = "macos")]
    unsafe {
        let mut limit: libc::rlimit = std::mem::zeroed();
        if libc::getrlimit(libc::RLIMIT_NOFILE, &mut limit) != 0 { return; }
        let mut kernel: libc::c_int = 0;
        let mut len = std::mem::size_of_val(&kernel);
        let known = libc::sysctlbyname(c"kern.maxfilesperproc".as_ptr(),
            (&mut kernel as *mut libc::c_int).cast(), &mut len, std::ptr::null_mut(), 0) == 0;
        let cap = if known && kernel > 0 { kernel as libc::rlim_t } else { 8192 };
        let target = (8192 as libc::rlim_t).min(limit.rlim_max).min(cap);
        if limit.rlim_cur < target {
            limit.rlim_cur = target;
            if libc::setrlimit(libc::RLIMIT_NOFILE, &limit) != 0 {
                eprintln!("Twilight: could not raise the process file limit: {}", std::io::Error::last_os_error());
            }
        }
    }
}
