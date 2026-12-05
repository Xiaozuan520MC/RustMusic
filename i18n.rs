//! 界面文案与语言定义。所有语言的文本都集中在这个文件里。

#[derive(Clone, Copy, PartialEq, Eq, Default, Debug)]
pub enum Lang {
    #[default]
    Zh,
    En,
    Ja,
    Ko,
}

impl Lang {
    pub const ALL: [Lang; 4] = [Lang::Zh, Lang::En, Lang::Ja, Lang::Ko];

    pub fn index(self) -> u32 {
        match self {
            Lang::Zh => 0,
            Lang::En => 1,
            Lang::Ja => 2,
            Lang::Ko => 3,
        }
    }

    pub fn from_index(index: u32) -> Self {
        match index {
            1 => Lang::En,
            2 => Lang::Ja,
            3 => Lang::Ko,
            _ => Lang::Zh,
        }
    }

    pub fn code(self) -> &'static str {
        match self {
            Lang::Zh => "zh",
            Lang::En => "en",
            Lang::Ja => "ja",
            Lang::Ko => "ko",
        }
    }

    pub fn from_code(code: &str) -> Option<Self> {
        match code.trim() {
            "zh" => Some(Lang::Zh),
            "en" => Some(Lang::En),
            "ja" => Some(Lang::Ja),
            "ko" => Some(Lang::Ko),
            _ => None,
        }
    }

    /// 语言选择器里显示的名称（用各语言自己的写法）。
    pub fn native_name(self) -> &'static str {
        match self {
            Lang::Zh => "中文",
            Lang::En => "English",
            Lang::Ja => "日本語",
            Lang::Ko => "한국어",
        }
    }
}

macro_rules! strings {
    ($($variant:ident => [$zh:literal, $en:literal, $ja:literal, $ko:literal $(,)?]),* $(,)?) => {
        #[derive(Clone, Copy)]
        pub enum Key {
            $($variant),*
        }

        pub fn t(lang: Lang, key: Key) -> &'static str {
            match key {
                $(Key::$variant => match lang {
                    Lang::Zh => $zh,
                    Lang::En => $en,
                    Lang::Ja => $ja,
                    Lang::Ko => $ko,
                }),*
            }
        }
    };
}

strings! {
    SearchPlaceholder => [
        "搜索歌曲、艺术家或专辑",
        "Search songs, artists or albums",
        "曲名・アーティスト・アルバムを検索",
        "곡, 아티스트, 앨범 검색",
    ],
    SettingsTooltip => [
        "设置 (Ctrl+,)",
        "Settings (Ctrl+,)",
        "設定 (Ctrl+,)",
        "설정 (Ctrl+,)",
    ],
    Favorites => ["收藏夹", "Favorites", "お気に入り", "즐겨찾기"],
    FavoritesHint => [
        "只看收藏的歌曲",
        "Show favorites only",
        "お気に入りの曲のみ表示",
        "즐겨찾기한 곡만 표시",
    ],
    ImportFolder => [
        "导入文件夹",
        "Import Folder",
        "フォルダを読み込む",
        "폴더 가져오기",
    ],
    ImportHint => [
        "扫描一个文件夹并导入其中的音乐",
        "Scan a folder and import its music",
        "フォルダをスキャンして音楽を読み込みます",
        "폴더를 스캔하여 음악을 가져옵니다",
    ],
    NoMusicYet => ["还没有音乐", "No music yet", "まだ音楽がありません", "아직 음악이 없습니다"],
    NoMusicHint => [
        "点击右上角「导入文件夹」，或直接选择音乐目录",
        "Use “Import Folder” in the top-right, or choose a music folder",
        "右上の「フォルダを読み込む」を押すか、音楽フォルダを選択してください",
        "오른쪽 위의 “폴더 가져오기”를 누르거나 음악 폴더를 선택하세요",
    ],
    ChooseFolder => [
        "选择音乐文件夹",
        "Choose Music Folder",
        "音楽フォルダを選択",
        "음악 폴더 선택",
    ],
    Scanning => [
        "正在扫描音乐…",
        "Scanning music…",
        "音楽をスキャン中…",
        "음악을 스캔하는 중…",
    ],
    NothingPlaying => ["未在播放", "Nothing playing", "再生していません", "재생 중인 곡 없음"],
    PickSong => [
        "选择一首歌曲开始播放",
        "Pick a song to start playing",
        "曲を選んで再生を開始",
        "곡을 선택하여 재생을 시작하세요",
    ],
    ShuffleOff => ["随机播放：关", "Shuffle: off", "シャッフル：オフ", "셔플: 꺼짐"],
    ShuffleOn => ["随机播放：开", "Shuffle: on", "シャッフル：オン", "셔플: 켜짐"],
    Previous => ["上一首", "Previous", "前へ", "이전 곡"],
    PlayPause => ["播放 / 暂停", "Play / Pause", "再生 / 一時停止", "재생 / 일시정지"],
    Next => ["下一首", "Next", "次へ", "다음 곡"],
    RepeatOff => ["循环播放：关", "Repeat: off", "リピート：オフ", "반복: 꺼짐"],
    RepeatAll => ["列表循环", "Repeat all", "全曲リピート", "전체 반복"],
    RepeatOne => ["单曲循环", "Repeat one", "1曲リピート", "한 곡 반복"],
    Lyrics => ["词", "LRC", "歌詞", "가사"],
    LyricsHint => [
        "显示 / 隐藏滚动歌词",
        "Show / hide scrolling lyrics",
        "スクロール歌詞の表示 / 非表示",
        "스크롤 가사 표시 / 숨기기",
    ],
    Mute => ["静音", "Mute", "ミュート", "음소거"],
    Unmute => ["取消静音", "Unmute", "ミュート解除", "음소거 해제"],
    Volume => ["音量", "Volume", "音量", "볼륨"],
    NoLyrics => ["暂无歌词", "No lyrics", "歌詞がありません", "가사 없음"],
    Help => ["使用帮助", "Help", "ヘルプ", "도움말"],
    HelpHeading => [
        "RustMusic 使用帮助",
        "RustMusic Help",
        "RustMusic ヘルプ",
        "RustMusic 도움말",
    ],
    GotIt => ["知道了", "Got it", "わかりました", "확인"],
    SettingsTitle => ["设置", "Settings", "設定", "설정"],
    Language => ["语言", "Language", "言語", "언어"],
    InterfaceLanguage => [
        "界面语言",
        "Interface language",
        "表示言語",
        "인터페이스 언어",
    ],
    OpenHelp => ["打开帮助", "Open Help", "ヘルプを開く", "도움말 열기"],
    About => [
        "RustMusic 0.1.2 · 纯 Rust + GTK4",
        "RustMusic 0.1.2 · Pure Rust + GTK4",
        "RustMusic 0.1.2 · Pure Rust + GTK4",
        "RustMusic 0.1.2 · Pure Rust + GTK4",
    ],
    Done => ["完成", "Done", "完了", "완료"],
    AddFavorite => [
        "收藏",
        "Add to favorites",
        "お気に入りに追加",
        "즐겨찾기에 추가",
    ],
    RemoveFavorite => [
        "取消收藏",
        "Remove from favorites",
        "お気に入りから削除",
        "즐겨찾기에서 제거",
    ],
    Delete => ["删除", "Delete", "削除", "삭제"],
    DeleteMusic => ["删除音乐", "Delete music", "曲を削除", "음악 삭제"],
    DeleteMusicHint => [
        "选择仅从列表移除，或同时删除磁盘上的文件。",
        "Remove it from the list, or delete the file from disk.",
        "リストから削除するか、ディスク上のファイルも削除します。",
        "목록에서 제거하거나 디스크의 파일도 삭제합니다.",
    ],
    RemoveFromList => [
        "仅从列表移除",
        "Remove from list",
        "リストからのみ削除",
        "목록에서만 제거",
    ],
    DeleteFile => [
        "删除文件",
        "Delete file",
        "ファイルを削除",
        "파일 삭제",
    ],
    DeleteFileFailed => [
        "无法删除文件",
        "Could not delete the file",
        "ファイルを削除できません",
        "파일을 삭제할 수 없습니다",
    ],
    Cancel => ["取消", "Cancel", "キャンセル", "취소"],
    RestoreRemoved => [
        "恢复已移除的歌曲",
        "Restore removed songs",
        "削除した曲を復元",
        "제거한 곡 복원",
    ],
    RemovedSongs => [
        "已移除的歌曲",
        "Removed songs",
        "削除した曲",
        "제거한 곡",
    ],
    NoRemovedSongs => [
        "没有已移除的歌曲",
        "No removed songs",
        "削除した曲はありません",
        "제거한 곡이 없습니다",
    ],
    ViewList => ["查看列表", "View list", "一覧を表示", "목록 보기"],
    Restore => ["恢复", "Restore", "復元", "복원"],
    SpatialSection => [
        "3D 空间音频",
        "3D Spatial Audio",
        "3D 空間オーディオ",
        "3D 공간 오디오",
    ],
    SpatialSpeed => [
        "环绕速度 (Hz)",
        "Rotation speed (Hz)",
        "回転速度 (Hz)",
        "회전 속도 (Hz)",
    ],
    SpatialWidth => ["空间宽度 (%)", "Width (%)", "広がり (%)", "공간 폭 (%)"],
    SpatialReverb => ["混响强度 (%)", "Reverb (%)", "残響 (%)", "잔향 (%)"],
    SpatialHint => [
        "调整参数后，点击歌曲行右侧的 3D 按钮生成「原名-3d.mp3」。",
        "After adjusting the parameters, click the 3D button on a song row to create “name-3d.mp3”.",
        "パラメータを調整し、曲行の 3D ボタンを押すと「元の名前-3d.mp3」を生成します。",
        "매개변수를 조정한 뒤 곡 행의 3D 버튼을 누르면 “원래 이름-3d.mp3”이 생성됩니다.",
    ],
    SpatialConvert => [
        "生成 3D 空间版本",
        "Create 3D spatial version",
        "3D 空間バージョンを作成",
        "3D 공간 버전 만들기",
    ],
    SpatialGenerating => [
        "正在生成 3D 空间版本…",
        "Creating 3D spatial version…",
        "3D 空間バージョンを生成中…",
        "3D 공간 버전 생성 중…",
    ],
    SpatialDone => [
        "已生成 3D 空间版本",
        "3D spatial version created",
        "3D 空間バージョンを作成しました",
        "3D 공간 버전을 만들었습니다",
    ],
    SpatialFailed => [
        "生成 3D 版本失败",
        "Failed to create 3D version",
        "3D バージョンの生成に失敗しました",
        "3D 버전 생성 실패",
    ],
    FfmpegMissing => [
        "未找到 ffmpeg，请先安装后再试。",
        "ffmpeg was not found. Please install it and try again.",
        "ffmpeg が見つかりません。インストールしてから再試行してください。",
        "ffmpeg를 찾을 수 없습니다. 설치한 후 다시 시도하세요.",
    ],
    ImportLyrics => [
        "导入歌词",
        "Import Lyrics",
        "歌詞を読み込む",
        "가사 가져오기",
    ],
    ImportLyricsFailed => [
        "无法读取歌词文件",
        "Could not read the lyrics file",
        "歌詞ファイルを読み込めません",
        "가사 파일을 읽을 수 없습니다",
    ],
    PlayError => [
        "无法播放该文件",
        "Unable to play this file",
        "このファイルを再生できません",
        "이 파일을 재생할 수 없습니다",
    ],
    FileLabel => ["文件：", "File: ", "ファイル：", "파일: "],
    DecoderHint => [
        "应用会优先使用内置解码器，失败时自动调用 ffmpeg。请确认系统已安装 ffmpeg，并且文件没有损坏。",
        "The built-in decoder is tried first, then ffmpeg. Make sure ffmpeg is installed and the file is not corrupted.",
        "まず内蔵デコーダーを使用し、失敗すると ffmpeg を呼び出します。ffmpeg がインストールされているか、ファイルが破損していないか確認してください。",
        "내장 디코더를 먼저 사용하고, 실패하면 ffmpeg로 전환합니다. ffmpeg가 설치되어 있고 파일이 손상되지 않았는지 확인하세요.",
    ],
    NoPlayable => [
        "没有找到可播放的音乐",
        "No playable music found",
        "再生できる音楽が見つかりません",
        "재생할 수 있는 음악이 없습니다",
    ],
    Scanned => ["已扫描：", "Scanned: ", "スキャン済み：", "검색함: "],
    ScanFailed => ["扫描失败", "Scan failed", "スキャン失敗", "검색 실패"],
    ScanFailedHint => [
        "无法读取该文件夹，请重试",
        "Could not read this folder. Please try again.",
        "このフォルダを読み取れません。もう一度お試しください。",
        "폴더를 읽을 수 없습니다. 다시 시도하세요.",
    ],
    SpeedPrefix => ["播放速度：", "Speed: ", "再生速度：", "재생 속도: "],
    SpeedSuffix => [
        "（点击切换）",
        " (click to change)",
        "（クリックで切替）",
        " (클릭하여 변경)",
    ],
    TrayShow => [
        "显示 RustMusic",
        "Show RustMusic",
        "RustMusic を表示",
        "RustMusic 표시",
    ],
    TrayQuit => ["退出", "Quit", "終了", "종료"],
}

/// 帮助正文使用 Pango markup，`&` 必须写成 `&amp;`。
pub fn help_body(lang: Lang) -> &'static str {
    match lang {
        Lang::Zh => {
            "<b>导入音乐</b>\n点击右上角「导入文件夹」选择音乐目录。\n\n\
             <b>播放</b>\n双击歌曲播放；空格播放 / 暂停；← / → 快退 / 快进 5 秒；↑ / ↓ 调节音量；Ctrl+F 搜索。\n\n\
             <b>歌词</b>\n点击播放栏「词」按钮打开滚动歌词，支持内嵌歌词和同名 .lrc。\n\n\
             <b>3D 空间音频</b>\n在设置中调整环绕速度、空间宽度和混响，然后点击歌曲行的「3D」按钮生成 xxx-3d.mp3。\n\n\
             <b>收藏与移除</b>\n歌曲右侧星标收藏；顶栏「收藏夹」只看收藏；垃圾桶可选择仅从列表移除（不删磁盘文件）或直接删除文件。\n\n\
             <b>后台播放</b>\n最小化窗口后音乐继续播放；关闭窗口会隐藏到系统托盘并继续播放；按 Ctrl+Q 或托盘「退出」才会退出程序。\n\n\
             <b>倍速</b>\n点击播放栏的速度按钮循环切换。"
        }
        Lang::En => {
            "<b>Import</b>\nUse “Import Folder” in the top-right to choose a music folder.\n\n\
             <b>Playback</b>\nDouble-click a song to play; Space to play/pause; ←/→ to seek 5 seconds; ↑/↓ to change volume; Ctrl+F to search.\n\n\
             <b>Lyrics</b>\nClick “LRC” in the player bar to show scrolling lyrics. Embedded lyrics and sidecar .lrc files are supported.\n\n\
             <b>3D spatial audio</b>\nAdjust rotation speed, width and reverb in Settings, then click the “3D” button on a song row to create xxx-3d.mp3.\n\n\
             <b>Favorites &amp; removal</b>\nStar a song to favorite it; “Favorites” filters the list; the trash button can remove it from the list only or delete the file from disk.\n\n\
             <b>Background</b>\nMinimize the window to keep playing; closing it hides to the system tray and keeps playing; press Ctrl+Q or use “Quit” in the tray to exit.\n\n\
             <b>Speed</b>\nClick the speed button to cycle through playback speeds."
        }
        Lang::Ja => {
            "<b>読み込み</b>\n右上の「フォルダを読み込む」から音楽フォルダを選択します。\n\n\
             <b>再生</b>\n曲をダブルクリックで再生；Space で再生 / 一時停止；← / → で5秒戻る / 進む；↑ / ↓ で音量調整；Ctrl+F で検索。\n\n\
             <b>歌詞</b>\n再生バーの「歌詞」ボタンでスクロール歌詞を表示。埋め込み歌詞と同名の .lrc に対応。\n\n\
             <b>3D 空間オーディオ</b>\n設定で回転速度・広がり・残響を調整し、曲行の「3D」ボタンで xxx-3d.mp3 を生成します。\n\n\
             <b>お気に入りと削除</b>\n曲右側の星でお気に入り登録；上部の「お気に入り」で絞り込み；ゴミ箱はリストからのみ削除するか、ファイル自体を削除するかを選べます。\n\n\
             <b>バックグラウンド再生</b>\n最小化しても再生は続きます；ウィンドウを閉じるとトレイに隠れて再生を続けます；Ctrl+Q またはトレイの「終了」で終了します。\n\n\
             <b>再生速度</b>\n再生バーの速度ボタンで切り替えます。"
        }
        Lang::Ko => {
            "<b>가져오기</b>\n오른쪽 위의 “폴더 가져오기”에서 음악 폴더를 선택하세요.\n\n\
             <b>재생</b>\n곡을 더블클릭하여 재생; Space로 재생 / 일시정지; ← / →로 5초 되감기 / 빨리감기; ↑ / ↓로 볼륨 조절; Ctrl+F로 검색.\n\n\
             <b>가사</b>\n재생 바의 “가사” 버튼으로 스크롤 가사를 표시합니다. 내장 가사와 같은 이름의 .lrc 파일을 지원합니다.\n\n\
             <b>3D 공간 오디오</b>\n설정에서 회전 속도, 공간 폭, 잔향을 조정한 뒤 곡 행의 “3D” 버튼을 눌러 xxx-3d.mp3을 생성합니다.\n\n\
             <b>즐겨찾기 및 삭제</b>\n곡 오른쪽의 별로 즐겨찾기; 상단 “즐겨찾기”로 필터링; 휴지통은 목록에서만 제거하거나 디스크의 파일을 삭제할 수 있습니다.\n\n\
             <b>백그라운드 재생</b>\n창을 최소화해도 재생이 계속됩니다; 창을 닫으면 트레이로 숨겨져 재생이 계속됩니다; Ctrl+Q 또는 트레이의 “종료”로 종료합니다.\n\n\
             <b>재생 속도</b>\n재생 바의 속도 버튼을 눌러 전환합니다."
        }
    }
}
