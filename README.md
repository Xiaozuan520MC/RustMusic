# RustMusic

纯 Rust + GTK4 写的本地音乐播放器，轻量、无广告、不需要联网。

当前版本：**v0.1.3**

## 功能

- 导入本地文件夹并自动扫描：MP3、FLAC、WAV、OGG、M4A、AAC 等
- 通过 lofty 读取标题、艺术家、专辑等标签，ffprobe 兜底时长
- 搜索、收藏夹、仅显示收藏
- 删除时可选择仅从资源库移除（不删磁盘文件，可在设置中恢复），或直接删除磁盘文件
- LRC 歌词逐句滚动，中英双语自动合并，当前句始终居中
- 支持为歌曲导入自定义 .lrc 歌词文件
- 可将歌曲转换为 3D 空间音频（依赖 ffmpeg），环绕速度、宽度、混响可调，输出 `xxx-3d.mp3` 并保留标签与歌词
- 0.5–2.0 倍速、音量记忆、随机与循环播放
- 中文 / English / 日本語 / 한국어 界面随时切换
- 最小化或关闭窗口后继续后台播放，可从系统托盘恢复或退出
- 内置解码器不支持时自动回退到 ffmpeg

## 依赖

构建：

- Rust（2021 edition）
- GTK 4.10 或更高版本
- pkg-config、C 编译器

运行：

- ffmpeg / ffprobe（可选，用于解码与时长兜底）
- Noto Sans CJK SC（用于统一界面字体，Debian 系为 fonts-noto-cjk）

Ubuntu / Debian：

```bash
sudo apt install libgtk-4-dev build-essential pkg-config ffmpeg fonts-noto-cjk
```

## 构建与运行

```bash
cargo build --release
```

## 配置

配置保存在 `~/.config/rustmusic/config`，包含音乐文件夹、音量、收藏、移除记录、自定义歌词、3D 参数和界面语言。

## License

[MIT](LICENSE) © 2026 Kernel Panic Cat
