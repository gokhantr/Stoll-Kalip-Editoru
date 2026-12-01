use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum M1EditorStatus {
    OriginalStoll,
    OurEditorCurrent,
    OurEditorDifferentVersion,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct M1Installation {
    pub version_label: String,
    pub bin_dir: PathBuf,
    pub target_exe: PathBuf,
    pub backup_exe: PathBuf,
    pub status: M1EditorStatus,
}

impl M1Installation {
    pub fn status_label_tr(&self) -> &'static str {
        match self.status {
            M1EditorStatus::OriginalStoll => "Orijinal Stoll Editörü",
            M1EditorStatus::OurEditorCurrent => "Stoll Kalıp Editörü (Aktif)",
            M1EditorStatus::OurEditorDifferentVersion => "Stoll Kalıp Editörü (Eski/Farklı kopya)",
        }
    }
}

fn file_fnv1a(path: &Path) -> Option<(u64, u64)> {
    let bytes = std::fs::read(path).ok()?;
    let mut h: u64 = 0xcbf29ce484222325;
    for &b in &bytes {
        h ^= b as u64;
        h = h.wrapping_mul(0x100000001b3);
    }
    Some((bytes.len() as u64, h))
}

fn binary_contains_our_marker(path: &Path) -> bool {
    let Ok(bytes) = std::fs::read(path) else {
        return false;
    };
    const MARKER: &[u8] = b"stoll_kalip_editoru";
    bytes.windows(MARKER.len()).any(|w| w == MARKER)
}

fn classify_m1_bin(bin_dir: &Path, current_sig: Option<(u64, u64)>) -> Option<M1Installation> {
    let target_exe = bin_dir.join("vecformeditor.exe");
    if !target_exe.is_file() {
        return None;
    }
    let backup_exe = bin_dir.join("vecformeditor_orj.exe");
    let version_label = bin_dir
        .parent()
        .and_then(|p| p.file_name())
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_else(|| bin_dir.to_string_lossy().into_owned());

    let target_sig = file_fnv1a(&target_exe);
    let is_current = current_sig.is_some() && target_sig == current_sig;
    let is_ours = is_current || backup_exe.is_file() || binary_contains_our_marker(&target_exe);

    let status = if is_current {
        M1EditorStatus::OurEditorCurrent
    } else if is_ours {
        M1EditorStatus::OurEditorDifferentVersion
    } else {
        M1EditorStatus::OriginalStoll
    };

    Some(M1Installation {
        version_label,
        bin_dir: bin_dir.to_path_buf(),
        target_exe,
        backup_exe,
        status,
    })
}

/// Scan standard Stoll M1plus installation roots (plus any custom M1plus path)
/// for `bin\vecformeditor.exe`, sorted newest version first.
pub fn discover_m1_installations(custom_defaultform: Option<&Path>) -> Vec<M1Installation> {
    let mut candidate_roots: Vec<PathBuf> = vec![
        PathBuf::from(r"C:\Program Files (x86)\Stoll\M1plus"),
        PathBuf::from(r"C:\Program Files\Stoll\M1plus"),
        PathBuf::from(r"D:\Stoll\M1plus"),
        PathBuf::from(r"E:\Stoll\M1plus"),
    ];
    if let Some(p) = custom_defaultform {
        for anc in p.ancestors() {
            if anc
                .file_name()
                .is_some_and(|n| n.to_string_lossy().eq_ignore_ascii_case("M1plus"))
            {
                candidate_roots.push(anc.to_path_buf());
                break;
            }
        }
    }

    let current_exe = std::env::current_exe().ok();
    let current_sig = current_exe.as_deref().and_then(file_fnv1a);

    let mut seen_bins: Vec<PathBuf> = Vec::new();
    let mut out: Vec<M1Installation> = Vec::new();

    for root in candidate_roots {
        let Ok(entries) = std::fs::read_dir(&root) else {
            continue;
        };
        for entry in entries.flatten() {
            let ver_dir = entry.path();
            if !ver_dir.is_dir() {
                continue;
            }
            let bin_dir = ver_dir.join("bin");
            if !bin_dir.is_dir() {
                continue;
            }
            let norm = bin_dir
                .canonicalize()
                .unwrap_or_else(|_| bin_dir.clone());
            if seen_bins.iter().any(|b| b == &norm) {
                continue;
            }
            seen_bins.push(norm);
            if let Some(inst) = classify_m1_bin(&bin_dir, current_sig) {
                out.push(inst);
            }
        }
    }

    out.sort_by(|a, b| {
        parse_m1_version_key(&b.version_label)
            .cmp(&parse_m1_version_key(&a.version_label))
            .then_with(|| b.version_label.cmp(&a.version_label))
    });
    out
}

/// Extract numeric version components from an M1plus folder name (e.g. `"10.0.1"` > `"9.2.0"`).
fn parse_m1_version_key(label: &str) -> Vec<u32> {
    label
        .split(|c: char| !c.is_ascii_digit())
        .filter(|s| !s.is_empty())
        .filter_map(|s| s.parse::<u32>().ok())
        .collect()
}

pub fn is_running_inside_m1_bin() -> bool {
    let Ok(cur) = std::env::current_exe() else {
        return false;
    };
    cur.file_name()
        .is_some_and(|n| n.to_string_lossy().eq_ignore_ascii_case("vecformeditor.exe"))
}

pub fn execute_m1_install_direct(bin_dir: &Path, source_exe: &Path) -> Result<(), String> {
    let target_exe = bin_dir.join("vecformeditor.exe");
    let backup_exe = bin_dir.join("vecformeditor_orj.exe");
    let tmp_old = bin_dir.join("vecformeditor_old_tmp.exe");
    let _ = std::fs::remove_file(&tmp_old);
    if !source_exe.is_file() {
        return Err(format!("Kaynak dosya bulunamadı: {}", source_exe.display()));
    }
    if target_exe == source_exe {
        return Err("Zaten M1plus içindeki kopya üzerinden çalışıyorsunuz.".to_string());
    }
    if !backup_exe.is_file() && target_exe.is_file() && !binary_contains_our_marker(&target_exe) {
        std::fs::copy(&target_exe, &backup_exe)
            .map_err(|e| format!("Orijinal yedeklenemedi ({}): {e}", backup_exe.display()))?;
    }
    if std::fs::copy(source_exe, &target_exe).is_err() {
        let renamed = std::fs::rename(&target_exe, &tmp_old).is_ok();
        if let Err(e) = std::fs::copy(source_exe, &target_exe) {
            if renamed {
                let _ = std::fs::rename(&tmp_old, &target_exe);
            }
            return Err(format!("Kopyalama başarısız ({}): {e}", target_exe.display()));
        }
    }
    Ok(())
}

pub fn execute_m1_restore_direct(bin_dir: &Path) -> Result<(), String> {
    let target_exe = bin_dir.join("vecformeditor.exe");
    let backup_exe = bin_dir.join("vecformeditor_orj.exe");
    let tmp_old = bin_dir.join("vecformeditor_old_tmp.exe");
    let _ = std::fs::remove_file(&tmp_old);
    if !backup_exe.is_file() {
        return Err("Orijinal yedek (vecformeditor_orj.exe) bulunamadı.".to_string());
    }
    // On Windows, a running `.exe` cannot be overwritten directly, but it CAN be renamed
    // on NTFS so the original `vecformeditor_orj.exe` can be restored immediately.
    if std::fs::copy(&backup_exe, &target_exe).is_err() {
        std::fs::rename(&target_exe, &tmp_old)
            .map_err(|e| format!("Çalışan dosya yeniden adlandırılamadı: {e}"))?;
        if let Err(e) = std::fs::copy(&backup_exe, &target_exe) {
            let _ = std::fs::rename(&tmp_old, &target_exe);
            return Err(format!("Orijinal editör geri yüklenemedi: {e}"));
        }
    }
    let _ = std::fs::remove_file(&backup_exe);
    Ok(())
}

/// Handle `--m1-install <bin_dir> <source_exe>` or `--m1-restore <bin_dir>` when spawned
/// elevated via UAC. Returns `Some(exit_code)` if handled, `None` for normal GUI startup.
pub fn try_handle_cli_action() -> Option<i32> {
    let args: Vec<std::ffi::OsString> = std::env::args_os().collect();
    if args.get(1).and_then(|s| s.to_str()) == Some("--m1-install") {
        let (Some(bin_dir), Some(src_exe)) = (args.get(2), args.get(3)) else {
            return Some(2);
        };
        return Some(match execute_m1_install_direct(Path::new(bin_dir), Path::new(src_exe)) {
            Ok(()) => 0,
            Err(_) => 1,
        });
    }
    if args.get(1).and_then(|s| s.to_str()) == Some("--m1-restore") {
        let Some(bin_dir) = args.get(2) else {
            return Some(2);
        };
        return Some(match execute_m1_restore_direct(Path::new(bin_dir)) {
            Ok(()) => 0,
            Err(_) => 1,
        });
    }
    None
}

#[cfg(windows)]
fn run_self_elevated(args_str: &str) -> Result<(), String> {
    use core::ffi::c_void;

    #[repr(C)]
    struct ShellExecuteInfoW {
        cb_size: u32,
        f_mask: u32,
        hwnd: *mut c_void,
        lp_verb: *const u16,
        lp_file: *const u16,
        lp_parameters: *const u16,
        lp_directory: *const u16,
        n_show: i32,
        h_inst_app: *mut c_void,
        lp_id_list: *mut c_void,
        lp_class: *const u16,
        hkey_class: *mut c_void,
        dw_hot_key: u32,
        h_icon_or_monitor: *mut c_void,
        h_process: *mut c_void,
    }

    #[link(name = "shell32")]
    extern "system" {
        fn ShellExecuteExW(p_exec_info: *mut ShellExecuteInfoW) -> i32;
    }
    #[link(name = "kernel32")]
    extern "system" {
        fn WaitForSingleObject(h_handle: *mut c_void, dw_milliseconds: u32) -> u32;
        fn GetExitCodeProcess(h_process: *mut c_void, lp_exit_code: *mut u32) -> i32;
        fn CloseHandle(h_object: *mut c_void) -> i32;
    }

    const SEE_MASK_NOCLOSEPROCESS: u32 = 0x0000_0040;
    const SW_HIDE: i32 = 0;

    let exe = std::env::current_exe().map_err(|e| format!("Uygulama yolu alınamadı: {e}"))?;
    let to_w = |s: &str| -> Vec<u16> { s.encode_utf16().chain(core::iter::once(0)).collect() };
    let verb_w = to_w("runas");
    let file_w = to_w(&exe.to_string_lossy());
    let params_w = to_w(args_str);

    let mut sei = ShellExecuteInfoW {
        cb_size: core::mem::size_of::<ShellExecuteInfoW>() as u32,
        f_mask: SEE_MASK_NOCLOSEPROCESS,
        hwnd: core::ptr::null_mut(),
        lp_verb: verb_w.as_ptr(),
        lp_file: file_w.as_ptr(),
        lp_parameters: params_w.as_ptr(),
        lp_directory: core::ptr::null(),
        n_show: SW_HIDE,
        h_inst_app: core::ptr::null_mut(),
        lp_id_list: core::ptr::null_mut(),
        lp_class: core::ptr::null(),
        hkey_class: core::ptr::null_mut(),
        dw_hot_key: 0,
        h_icon_or_monitor: core::ptr::null_mut(),
        h_process: core::ptr::null_mut(),
    };

    let ok = unsafe { ShellExecuteExW(&mut sei) };
    if ok == 0 || sei.h_process.is_null() {
        return Err("Yönetici izni (UAC) onaylanmadı veya başlatılamadı.".to_string());
    }

    unsafe {
        let _ = WaitForSingleObject(sei.h_process, 15_000);
        let mut exit_code: u32 = 1;
        let _ = GetExitCodeProcess(sei.h_process, &mut exit_code);
        let _ = CloseHandle(sei.h_process);
        if exit_code == 0 {
            Ok(())
        } else {
            Err("Yönetici işlemi başarısız oldu (M1plus açık olabilir).".to_string())
        }
    }
}

#[cfg(not(windows))]
fn run_self_elevated(_args_str: &str) -> Result<(), String> {
    Err("Yönetici yükseltmesi yalnızca Windows'ta desteklenir.".to_string())
}

pub fn install_our_editor_to_m1(bin_dir: &Path) -> Result<String, String> {
    if is_running_inside_m1_bin() {
        return Err(
            "Şu an M1plus içindeki vecformeditor.exe kopyasından çalışıyorsunuz; güncellemek için masaüstü/indirilen Stoll_Kalip_Editoru.exe dosyasını açın."
                .to_string(),
        );
    }
    let source_exe =
        std::env::current_exe().map_err(|e| format!("Uygulama yolu alınamadı: {e}"))?;
    match execute_m1_install_direct(bin_dir, &source_exe) {
        Ok(()) => Ok("Stoll Kalıp Editörü, M1plus varsayılan editörü olarak ayarlandı.".to_string()),
        Err(_) => {
            let bin_str = bin_dir.to_string_lossy();
            let src_str = source_exe.to_string_lossy();
            let args = format!(
                "--m1-install \"{}\" \"{}\"",
                bin_str.trim_end_matches('\\'),
                src_str.trim_end_matches('\\')
            );
            run_self_elevated(&args)?;
            Ok("Stoll Kalıp Editörü, M1plus varsayılan editörü olarak ayarlandı.".to_string())
        }
    }
}

pub fn restore_original_m1_editor(bin_dir: &Path) -> Result<String, String> {
    match execute_m1_restore_direct(bin_dir) {
        Ok(()) => Ok("Orijinal Stoll M1plus editörü (vecformeditor.exe) geri yüklendi.".to_string()),
        Err(_) => {
            let bin_str = bin_dir.to_string_lossy();
            let args = format!("--m1-restore \"{}\"", bin_str.trim_end_matches('\\'));
            run_self_elevated(&args)?;
            Ok("Orijinal Stoll M1plus editörü (vecformeditor.exe) geri yüklendi.".to_string())
        }
    }
}
