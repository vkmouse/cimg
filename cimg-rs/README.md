# cimg-rs

支援 Windows（WebView2）與 Linux（WebKitGTK）。

## 環境變數

全部必填，缺任何一個（含空字串）都會啟動失敗，不分執行模式。

| 環境變數 | 說明 |
|---|---|
| `CIMG_URL` | 開啟的頁面網址 |
| `CIMG_USER_PROFILE_COOKIE` | userProfile cookie 的名稱 |
| `CIMG_USER_INFO_COOKIE` | userInfo cookie 的名稱 |
| `CIMG_GET_FILE_LIST_API_URL` | 要攔截的 getFileList API 網址 |
| `CIMG_GET_DETAIL_INFO_API_URL` | 要攔截的 getDetailInfo API 網址 |
| `CIMG_GET_BUCKET_INFO_API_URL` | 要攔截的 getBucketInfo API 網址 |
| `CF_BASE_URL` | `--sync` 使用的 CF Pages base URL（不含路徑） |
| `DATA_DIR` | 本機資料目錄（sqlite、webview 的 cookie / cache） |
| `CF_ACCESS_CLIENT_ID` | Cloudflare Access Service Token 的 Client ID |
| `CF_ACCESS_CLIENT_SECRET` | Cloudflare Access Service Token 的 Client Secret |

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

開視窗需要圖形顯示，沒有桌面可用 Xvfb
（`xvfb-run -a target/release/cimg-rs`）；需要手動登入時要用看得到畫面的桌面。
`--sync` 與 `--update-photo-bursts` 不需要圖形顯示。
