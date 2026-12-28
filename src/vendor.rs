//! Which folders hold other people's code: the libraries that STM32 and ESP32 projects carry along.
use std::path::Path;
use std::sync::{Arc, Mutex};

/// Folders known by name. The second part is a file that proves it; empty = the name is enough.
const LIBRARIES: [(&str, &[&str]); 12] = [("cmsis", &[]), ("managed_components", &[]), (".pio", &[]), ("lvgl", &["lvgl.h"]), ("freertos", &["tasks.c", "Source/tasks.c", "FreeRTOS-Kernel/tasks.c"]), ("fatfs", &["ff.c", "src/ff.c", "source/ff.c"]),
    ("lwip", &["src/core/tcp.c", "lwip/src/core/tcp.c"]), ("mbedtls", &["library/aes.c", "mbedtls/library/aes.c"]), ("esp-idf", &["components/esp_system", "tools/idf.py"]), ("u8g2", &["csrc/u8g2.h", "src/clib/u8g2.h"]), ("tinyusb", &["src/tusb.c"]), ("build", &["CMakeCache.txt", "build.ninja"])];
/// Is this folder vendor code? Never by the names `Drivers`, `components` or `lib`: people keep their own code there.
pub fn is_vendor(d: &Path) -> bool {
    let n = d.file_name().unwrap_or_default().to_string_lossy().to_lowercase(); let up = d.parent().and_then(|p| p.file_name()).unwrap_or_default().to_string_lossy().to_lowercase();
    (n.starts_with("stm32") && n.ends_with("_hal_driver")) || (up == "middlewares" && matches!(n.as_str(), "st" | "third_party")) || LIBRARIES.iter().any(|(l, proof)| *l == n && (proof.is_empty() || proof.iter().any(|f| d.join(f).exists())))
}
/// Every file of the project, and the vendor folders that were left out. Folders in `.gitignore` or `.scmtignore` are never read.
pub fn walk(root: &Path, all: bool) -> (Vec<ignore::DirEntry>, Vec<std::path::PathBuf>) {
    let out = Arc::new(Mutex::new(vec![])); let o = out.clone(); let mut b = ignore::WalkBuilder::new(root); b.require_git(false).add_custom_ignore_filename(".scmtignore").sort_by_file_path(|a, b| a.cmp(b));
    if !all { b.filter_entry(move |e| { let v = e.depth() > 0 && e.file_type().is_some_and(|t| t.is_dir()) && is_vendor(e.path()); if v { o.lock().unwrap().push(e.path().to_path_buf()) } !v }); }
    let v = b.build().flatten().filter(|e| e.file_type().is_some_and(|t| t.is_file())).collect(); let s = std::mem::take(&mut *out.lock().unwrap()).into_iter().filter(|d| all || has_code(d)).collect(); (v, s)
}
/// A build folder repeats the names of the vendor folders but holds no code.
fn has_code(d: &Path) -> bool { ignore::WalkBuilder::new(d).standard_filters(false).build().flatten().any(|e| e.path().extension().and_then(|x| x.to_str()).is_some_and(|x| crate::c::is_c(x) || matches!(x, "s" | "S"))) }
