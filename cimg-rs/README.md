# cimg-rs

支援 Windows（WebView2）與 Linux（WebKitGTK）。

## Windows

```powershell
cargo build --release     # → target\release\cimg-rs.exe
```

## Linux

X11 與 Wayland 皆可。Ubuntu 24.04 的編譯依賴：

```bash
sudo apt-get install libwebkit2gtk-4.1-dev libgtk-3-dev libsoup-3.0-dev libxdo-dev
cargo build --release     # → target/release/cimg-rs
```

環境變數兩個平台相同，清單見 `src/config.rs`。開視窗需要圖形顯示，沒有桌面可用 Xvfb
（`xvfb-run -a target/release/cimg-rs`）；需要手動登入時要用看得到畫面的桌面。
`--sync` 與 `--update-photo-bursts` 不需要圖形顯示。
