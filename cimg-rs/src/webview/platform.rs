//! Linux（WebKitGTK）專用的啟動準備。Windows（WebView2）不需要。

/// 在 GTK 初始化之前呼叫。
///
/// 這兩個旗標讓 WebKitGTK 在沒有 GPU 的環境（Xvfb、容器、遠端桌面）不會畫面空白或崩潰。
/// 使用者自己設過就尊重他的設定。
pub fn prepare_process() {
    for (key, value) in [
        ("WEBKIT_DISABLE_DMABUF_RENDERER", "1"),
        ("WEBKIT_DISABLE_COMPOSITING_MODE", "1"),
    ] {
        if std::env::var_os(key).is_none() {
            std::env::set_var(key, value);
        }
    }
}

/// 沒有圖形顯示時 GTK 會直接崩潰；先檢查，給一個看得懂的錯誤。
pub fn check_display() -> Result<(), String> {
    let has = |key: &str| std::env::var_os(key).is_some_and(|v| !v.is_empty());
    if has("DISPLAY") || has("WAYLAND_DISPLAY") {
        Ok(())
    } else {
        Err(
            "找不到圖形顯示（DISPLAY 沒有設定）。沒有桌面的機器請先啟動虛擬桌面，\
             例如 `Xvfb :1 -screen 0 1280x800x24 &`，再設 `DISPLAY=:1`。"
                .to_string(),
        )
    }
}
