//! Static English -> (FR, RU, ZH) translation table (Part 1).
//! Covers ai_knowledge, ai_optimizer, app_lifecycle, app_uninstaller, backup_manager,
//! capsules, desktop, diag_report, ecoqos, network_quality, routes, and win_helpers.

pub fn lookup_part1(en: &str, lang: &str) -> Option<&'static str> {
    let (fr, ru, zh): (&'static str, &'static str, &'static str) = match en {
        // ---- ai_knowledge.rs ----
        "System Protected (Locked)" => (
            "Protégé par le système (verrouillé)",
            "Защищено системой (заблокировано)",
            "受系统保护（已锁定）",
        ),
        "System Item" => ("Élément système", "Системный элемент", "系统项"),
        "Protected System Item" => (
            "Élément système protégé",
            "Защищённый системный элемент",
            "受保护的系统项",
        ),
        "Critical startup entry linked to Windows OS, security protection, or core hardware drivers." => (
            "Entrée de démarrage critique liée à Windows, à la sécurité ou aux pilotes matériels essentiels.",
            "Критическая запись автозагрузки, связанная с Windows, защитой или основными драйверами.",
            "与 Windows 系统、安全防护或核心硬件驱动相关的关键启动项。",
        ),
        "Locked read-only by Core Optimizer because disabling it could impair system stability, security, or core hardware." => (
            "Verrouillé en lecture seule par Core Optimizer car sa désactivation pourrait nuire à la stabilité, la sécurité ou au matériel.",
            "Заблокировано Core Optimizer только для чтения, так как отключение может нарушить стабильность, защиту или работу оборудования.",
            "已被 Core Optimizer 锁定为只读，禁用此项可能会影响系统稳定性、安全性或核心硬件功能。",
        ),
        "Protected against modification." => (
            "Protégé contre toute modification.",
            "Защищено от изменений.",
            "受保护，禁止修改。",
        ),
        "Third-party background task triggered on a schedule or at Windows login via Task Scheduler." => (
            "Tâche d’arrière-plan tierce lancée selon un planning ou à l’ouverture de session via le Planificateur de tâches.",
            "Сторонняя фоновая задача, запускаемая по расписанию или при входе в Windows через Планировщик задач.",
            "通过任务计划程序按计划或在 Windows 登录时触发的第三方后台任务。",
        ),
        "Third-party startup application launched automatically via the Windows Registry Run key." => (
            "Application tierce lancée automatiquement au démarrage via la clé Run du registre Windows.",
            "Стороннее приложение автозагрузки, запускаемое автоматически через ветку Run реестра Windows.",
            "通过 Windows 注册表 Run 键值随系统自动启动的第三方应用程序。",
        ),
        "Auto-starting shortcut placed in your Windows Startup folder." => (
            "Raccourci à démarrage automatique placé dans le dossier Démarrage de Windows.",
            "Ярлык автозапуска, расположенный в папке «Автозагрузка» Windows.",
            "位于 Windows 启动文件夹中的自动启动快捷方式。",
        ),
        "Optional system or application entry detected by Core Optimizer." => (
            "Entrée système ou applicative facultative détectée par Core Optimizer.",
            "Необязательная системная или прикладная запись, обнаруженная Core Optimizer.",
            "Core Optimizer 检测到的可选系统或应用程序条目。",
        ),
        "Optional App / Task" => (
            "Application / tâche facultative",
            "Необязательное приложение / задача",
            "可选应用 / 任务",
        ),
        "Safe to Disable • 1-Click Undo" => (
            "Désactivation sûre • Annulation en 1 clic",
            "Безопасно отключить • Откат в 1 клик",
            "可安全禁用 • 一键撤销",
        ),
        "Not required by Windows OS. Disabling does not uninstall the program — it only stops automatic startup at login." => (
            "Non requis par Windows. La désactivation ne désinstalle pas le programme : elle empêche uniquement son lancement automatique.",
            "Не требуется для работы Windows. Отключение не удаляет программу — оно лишь убирает автозапуск при входе.",
            "Windows 系统运行不依赖此项。禁用不会卸载程序，仅阻止其随开机自动启动。",
        ),
        "An automatic BackupSnapshot is saved first; re-enable anytime in 1 click." => (
            "Un instantané de sauvegarde est créé automatiquement ; réactivez-le à tout moment en 1 clic.",
            "Сначала автоматически создаётся снимок резервной копии — можно включить обратно в 1 клик.",
            "操作前会自动创建备份快照，随时可一键重新启用。",
        ),
        "Open Startup & Tasks" => (
            "Ouvrir Démarrage et tâches",
            "Открыть Автозагрузку и задачи",
            "打开启动项与任务",
        ),
        "Currently ENABLED" => ("Actuellement ACTIVÉ", "Сейчас ВКЛЮЧЕНО", "当前已启用"),
        "Currently DISABLED" => ("Actuellement DÉSACTIVÉ", "Сейчас ОТКЛЮЧЕНО", "当前已禁用"),
        "🚀 Open Startup & Tasks" => (
            "🚀 Ouvrir Démarrage et tâches",
            "🚀 Открыть Автозагрузку и задачи",
            "🚀 打开启动项与任务",
        ),

        // ---- ai_optimizer.rs ----
        "Gaming & Max FPS" => ("Jeu et FPS max", "Игры и макс. FPS", "游戏与最高帧率"),
        "Quiet & Power Saver" => (
            "Silencieux et économie d’énergie",
            "Тишина и энергосбережение",
            "静音与节能",
        ),
        "Balanced & Productivity" => (
            "Équilibré et productivité",
            "Баланс и продуктивность",
            "平衡与高效办公",
        ),
        "High Performance" => ("Hautes performances", "Высокая производительность", "高性能"),
        "+5-10% CPU Responsiveness" => (
            "+5–10 % réactivité CPU",
            "+5–10% отзывчивости ЦП",
            "CPU 响应速度提升 5-10%",
        ),
        "Power Saver" => ("Économie d’énergie", "Экономия энергии", "节能模式"),
        "-20% Idle Power & Fan Noise" => (
            "-20 % conso au repos et bruit",
            "-20% энергопотребления и шума в простое",
            "待机功耗与风扇噪音降低 20%",
        ),
        "Balanced" => ("Équilibré", "Сбалансированный", "平衡"),
        "Balanced CPU Boost & Efficiency" => (
            "Turbo CPU et efficacité équilibrés",
            "Баланс частоты ЦП и эффективности",
            "兼顾 CPU 加速与能效",
        ),
        "Power & CPU" => ("Alimentation et CPU", "Питание и ЦП", "电源与处理器"),
        "Windows Power Plan Profile" => (
            "Profil du mode d’alimentation Windows",
            "Профиль схемы питания Windows",
            "Windows 电源计划配置",
        ),
        "Memory & Hardware" => ("Mémoire et matériel", "Память и оборудование", "内存与硬件"),
        "Low RAM Speed — Enable BIOS XMP / D.O.C.P" => (
            "Fréquence RAM basse — Activez XMP / D.O.C.P dans le BIOS",
            "Низкая частота ОЗУ — включите XMP / D.O.C.P в BIOS",
            "内存频率偏低 — 建议在 BIOS 中开启 XMP / D.O.C.P",
        ),
        "+8-15% CPU & Gaming FPS" => (
            "+8–15 % performances CPU et FPS en jeu",
            "+8–15% к скорости ЦП и FPS в играх",
            "CPU 与游戏帧率提升 8-15%",
        ),
        "Gaming & GPU" => ("Jeu et GPU", "Игры и видеокарта", "游戏与显卡"),
        "Windows Game Mode (Prevent Background Interrupts)" => (
            "Mode Jeu Windows (éviter les interruptions d’arrière-plan)",
            "Игровой режим Windows (защита от фоновых прерываний)",
            "Windows 游戏模式（减少后台干扰）",
        ),
        "On" => ("Activé", "Вкл.", "开启"),
        "Off" => ("Désactivé", "Выкл.", "关闭"),
        "On (Enabled)" => ("Activé", "Включено", "已开启"),
        "Smoother 1% Low FPS" => (
            "1 % Low FPS plus fluides",
            "Более плавный 1% Low FPS",
            "1% Low 帧率更稳定流畅",
        ),
        "Minimizes Windows Update notifications and background task interruptions during games and fullscreen apps for steadier frametimes." => (
            "Réduit les notifications Windows Update et les tâches d’arrière-plan pendant les jeux et applications plein écran pour des frametimes plus stables.",
            "Сводит к минимуму уведомления Windows Update и фоновые прерывания во время игр и полноэкранных приложений для стабильного времени кадра.",
            "在游戏和全屏应用期间减少 Windows 更新通知和后台任务打断，带来更稳定的帧时间。",
        ),
        "Xbox Game DVR Background Recording" => (
            "Enregistrement en arrière-plan Xbox Game DVR",
            "Фоновая запись Xbox Game DVR",
            "Xbox Game DVR 后台录制",
        ),
        "Off (Optimal)" => ("Désactivé (optimal)", "Выкл. (оптимально)", "关闭（最佳）"),
        "On (Background Capture)" => (
            "Activé (capture d’arrière-plan)",
            "Вкл. (фоновая запись)",
            "开启（后台录制中）",
        ),
        "Off (FPS & GPU Gain)" => (
            "Désactivé (gain FPS et GPU)",
            "Выкл. (прирост FPS и ГП)",
            "关闭（提升帧率与显卡性能）",
        ),
        "Off Recommended" => ("Désactivation recommandée", "Рекомендуется выкл.", "建议关闭"),
        "+5-12% CPU/GPU & Smoother Frametimes" => (
            "+5–12 % CPU/GPU et frametimes plus fluides",
            "+5–12% ресурсов ЦП/ГП и ровнее фреймтайм",
            "CPU/GPU 性能提升 5-12%，帧时间更平滑",
        ),
        "When enabled, Xbox Game DVR continuously buffers video in the background, consuming CPU/GPU. Disabling it is 100% reversible." => (
            "Lorsqu’il est activé, Xbox Game DVR enregistre en continu en arrière-plan et consomme CPU/GPU. La désactivation est 100 % réversible.",
            "Когда включён, Xbox Game DVR постоянно буферизирует видео в фоне, нагружая ЦП и видеокарту. Отключение на 100% обратимо.",
            "开启后 Xbox Game DVR 会在后台持续缓存视频，占用 CPU/GPU 资源。禁用后 100% 可恢复。",
        ),
        "UI & Latency" => ("Interface et latence", "Интерфейс и задержка", "界面与延迟"),
        "Desktop Transparency & Window Animation Tuning" => (
            "Réglage transparence du bureau et animations de fenêtres",
            "Настройка прозрачности и анимаций окон рабочего стола",
            "桌面透明效果与窗口动画调优",
        ),
        "Performance Mode" => ("Mode Performances", "Режим производительности", "性能模式"),
        "Standard Effects On" => (
            "Effets standard activés",
            "Стандартные эффекты вкл.",
            "标准特效已开启",
        ),
        "Transparency & Animations Off" => (
            "Transparence et animations désactivées",
            "Прозрачность и анимации выкл.",
            "关闭透明与动画效果",
        ),
        "Snappier Desktop & Lower DWM Load" => (
            "Bureau plus réactif et charge DWM réduite",
            "Более отзывчивый рабочий стол и меньше нагрузка на DWM",
            "桌面更跟手，降低 DWM 负载",
        ),
        "Disables Windows Acrylic transparency and minimize animations to lower Desktop Window Manager (DWM) GPU/RAM overhead." => (
            "Désactive la transparence Acrylic et les animations de réduction afin d’alléger la charge GPU/RAM du Gestionnaire de fenêtres (DWM).",
            "Отключает прозрачность Windows Acrylic и анимацию сворачивания, снижая нагрузку DWM на видеокарту и ОЗУ.",
            "关闭 Windows 亚克力透明效果和窗口最小化动画，降低桌面窗口管理器 (DWM) 的显卡和内存开销。",
        ),
        "Desktop Visual Effects Balance" => (
            "Équilibre des effets visuels du bureau",
            "Баланс визуальных эффектов рабочего стола",
            "桌面视觉效果平衡",
        ),
        "Smooth Standard Effects" => (
            "Effets standard fluides",
            "Плавные стандартные эффекты",
            "流畅的标准视觉效果",
        ),
        "Comfortable Productivity UI" => (
            "Interface confortable pour la productivité",
            "Комфортный интерфейс для работы",
            "舒适高效的办公界面",
        ),
        "Keeps modern Windows transparency and smooth window effects enabled for productivity." => (
            "Conserve la transparence moderne et les effets de fenêtres fluides pour un confort optimal au travail.",
            "Сохраняет современную прозрачность Windows и плавные эффекты окон для комфортной работы.",
            "保留现代 Windows 透明效果与流畅的窗口动画，提升日常办公体验。",
        ),
        "Graphics Card" => ("Carte graphique", "Видеокарта", "显卡"),
        "Enabled (HAGS=2)" => ("Activé (HAGS=2)", "Включено (HAGS=2)", "已启用 (HAGS=2)"),
        "Off / Default" => ("Désactivé / Par défaut", "Выкл. / По умолчанию", "关闭 / 默认"),
        "Enabled (Windows Graphics Settings)" => (
            "Activé (Paramètres graphiques Windows)",
            "Включено (Параметры графики Windows)",
            "已启用（Windows 图形设置）",
        ),
        "Lower Input Latency" => (
            "Latence d’entrée réduite",
            "Ниже задержка ввода",
            "更低的输入延迟",
        ),
        "Offloads GPU memory scheduling from the CPU to the graphics card to reduce latency. Opens Windows Graphics Settings directly." => (
            "Délègue la planification mémoire GPU du CPU vers la carte graphique pour réduire la latence. Ouvre directement les Paramètres graphiques Windows.",
            "Переносит планирование видеопамяти с ЦП на видеокарту для снижения задержки. Открывает параметры графики Windows.",
            "将显存调度从 CPU 转移至显卡处理以降低延迟。点击可直接打开 Windows 图形设置。",
        ),
        "Network & Latency" => ("Réseau et latence", "Сеть и задержка", "网络与延迟"),
        "Flush DNS Resolver Cache" => (
            "Vider le cache de résolution DNS",
            "Очистить кэш DNS-резолвера",
            "刷新 DNS 解析缓存",
        ),
        "Flushed (Saved)" => ("Vidé (enregistré)", "Очищено (сохранено)", "已刷新（已保存）"),
        "Stale DNS entries may accumulate" => (
            "Des entrées DNS obsolètes peuvent s’accumuler",
            "Могут накапливаться устаревшие записи DNS",
            "可能累积过时的 DNS 记录",
        ),
        "Clean DNS Cache" => ("Cache DNS propre", "Чистый кэш DNS", "清理 DNS 缓存"),
        "Faster Domain Resolution" => (
            "Résolution de domaines plus rapide",
            "Быстрее разрешение доменов",
            "域名解析更快",
        ),
        "Runs `ipconfig /flushdns` to clear stale routing records and improve browser and game server connection response." => (
            "Exécute `ipconfig /flushdns` pour effacer les anciens enregistrements et accélérer les connexions navigateur et serveurs de jeu.",
            "Выполняет `ipconfig /flushdns` для очистки устаревших записей и ускорения отклика браузера и игровых серверов.",
            "运行 `ipconfig /flushdns` 清除过期路由记录，加快浏览器和游戏服务器连接响应。",
        ),
        "Cleaned (locked files preserved)" => (
            "Nettoyé (fichiers verrouillés conservés)",
            "Очищено (занятые файлы сохранены)",
            "已清理（已跳过占用文件）",
        ),
        "Awaiting scan" => ("En attente d’analyse", "Ожидание сканирования", "等待扫描"),
        "Clean Disk" => ("Disque propre", "Чистый диск", "磁盘干净"),
        "Storage & Boot" => ("Stockage et démarrage", "Хранилище и запуск", "存储与启动"),
        "Temporary Files & App Cache Cleanup" => (
            "Nettoyage des fichiers temporaires et caches d’applis",
            "Очистка временных файлов и кэша приложений",
            "临时文件与应用缓存清理",
        ),
        "< 150 MB Clean Cache" => (
            "< 150 Mo cache propre",
            "< 150 МБ чистый кэш",
            "小于 150 MB 洁净缓存",
        ),
        "Safely removes unlocked files from %TEMP%, browser, and developer caches to reclaim SSD space and responsiveness." => (
            "Supprime en toute sécurité les fichiers non verrouillés de %TEMP% et des caches navigateur/développeur pour libérer l’espace SSD.",
            "Безопасно удаляет незанятые файлы из %TEMP%, кэша браузеров и инструментов разработки для освобождения SSD.",
            "安全清理 %TEMP%、浏览器和开发者缓存中未占用的文件，释放 SSD 空间并提升响应速度。",
        ),
        "Checking" => ("Vérification...", "Проверка...", "正在检查"),
        "Streamline Startup Applications" => (
            "Alléger les applications au démarrage",
            "Оптимизация программ в автозагрузке",
            "精简开机启动应用程序",
        ),
        "<= 6 Essential Apps" => (
            "<= 6 applis essentielles",
            "<= 6 важных программ",
            "<= 6 个核心应用",
        ),
        "~6-10s Faster Boot Time" => (
            "Démarrage ~6–10 s plus rapide",
            "Загрузка быстрее на ~6–10 с",
            "开机速度约快 6-10 秒",
        ),
        "Disabling unnecessary startup apps shortens boot time and frees background RAM." => (
            "Désactiver les applications inutiles au démarrage accélère le lancement et libère de la RAM en arrière-plan.",
            "Отключение лишних программ в автозагрузке ускоряет запуск системы и освобождает фоновую ОЗУ.",
            "禁用不必要的开机启动项可缩短启动时间并释放后台内存。",
        ),
        "Reading hardware profile..." => (
            "Lecture du profil matériel...",
            "Чтение профиля оборудования...",
            "正在读取硬件配置...",
        ),
        "Read-only guide; opens relevant Windows/BIOS setting." => (
            "Guide en lecture seule ; ouvre le paramètre Windows/BIOS correspondant.",
            "Справка только для чтения; открывает нужную настройку Windows/BIOS.",
            "只读指南；将打开对应的 Windows/BIOS 设置。",
        ),
        "Already Optimized" => ("Déjà optimisé", "Уже оптимизировано", "已优化"),
        "Manual Guide" => ("Guide manuel", "Ручная настройка", "手动指南"),
        "Will Change" => ("Sera modifié", "Будет изменено", "将更改"),
        "Automatic Snapshot backup is saved before changes (1-click reversible)." => (
            "Un instantané de sauvegarde automatique est enregistré avant modification (réversible en 1 clic).",
            "Перед изменениями автоматически сохраняется снимок резервной копии (откат в 1 клик).",
            "更改前会自动保存备份快照（支持一键还原）。",
        ),
        "Registry & power tweaks are snapshot-reversible; temp files are cleaned." => (
            "Les réglages registre/alimentation sont réversibles par instantané ; les fichiers temporaires sont nettoyés.",
            "Твики реестра и питания обратимы через снимок; временные файлы очищаются.",
            "注册表与电源微调均可通过快照还原，临时文件将被安全清理。",
        ),
        "Power plan set to 'High Performance'." => (
            "Mode d’alimentation défini sur « Hautes performances ».",
            "Схема питания переключена на «Высокая производительность».",
            "电源计划已切换为“高性能”。",
        ),
        "Power plan set to 'Balanced'." => (
            "Mode d’alimentation défini sur « Équilibré ».",
            "Схема питания переключена на «Сбалансированная».",
            "电源计划已切换为“平衡”。",
        ),
        "Power plan set to 'Power Saver'." => (
            "Mode d’alimentation défini sur « Économie d’énergie ».",
            "Схема питания переключена на «Экономия энергии».",
            "电源计划已切换为“节能”。",
        ),
        "Windows Game Mode enabled." => (
            "Mode Jeu Windows activé.",
            "Игровой режим Windows включён.",
            "已启用 Windows 游戏模式。",
        ),
        "Xbox Game DVR background capture disabled (reversible)." => (
            "Capture d’arrière-plan Xbox Game DVR désactivée (réversible).",
            "Фоновая запись Xbox Game DVR отключена (обратимо).",
            "已关闭 Xbox Game DVR 后台录制（可恢复）。",
        ),
        "Xbox Game DVR restored to default." => (
            "Xbox Game DVR rétabli par défaut.",
            "Xbox Game DVR восстановлен по умолчанию.",
            "已恢复 Xbox Game DVR 默认设置。",
        ),
        "Transparency and animations set to performance mode." => (
            "Transparence et animations réglées sur le mode performances.",
            "Прозрачность и анимации переведены в режим производительности.",
            "透明效果与窗口动画已设为性能模式。",
        ),
        "Standard Windows visual effects restored." => (
            "Effets visuels standard de Windows rétablis.",
            "Стандартные визуальные эффекты Windows восстановлены.",
            "已恢复 Windows 标准视觉效果。",
        ),
        "Unknown action." => ("Action inconnue.", "Неизвестное действие.", "未知操作。"),
        "Active network adapter not found." => (
            "Carte réseau active introuvable.",
            "Активный сетевой адаптер не найден.",
            "未找到活动的网络适配器。",
        ),
        "No valid DNS provider or IPv4 address selected." => (
            "Aucun fournisseur DNS ni adresse IPv4 valide sélectionné.",
            "Не выбран допустимый DNS-провайдер или IPv4-адрес.",
            "未选择有效的 DNS 服务商或 IPv4 地址。",
        ),
        "Automatic (DHCP)" => ("Automatique (DHCP)", "Автоматически (DHCP)", "自动 (DHCP)"),
        "Custom" => ("Personnalisé", "Пользовательский", "自定义"),
        "DNS Cache → Flushed (ipconfig /flushdns)" => (
            "Cache DNS → Vidé (ipconfig /flushdns)",
            "Кэш DNS → Очищен (ipconfig /flushdns)",
            "DNS 缓存 → 已刷新 (ipconfig /flushdns)",
        ),
        "DNS flush is only supported on Windows." => (
            "Le vidage DNS est uniquement pris en charge sur Windows.",
            "Очистка DNS поддерживается только в Windows.",
            "仅在 Windows 上支持刷新 DNS 缓存。",
        ),
        "DNS resolver cache flushed successfully." => (
            "Cache de résolution DNS vidé avec succès.",
            "Кэш DNS-резолвера успешно очищен.",
            "已成功刷新 DNS 解析缓存。",
        ),

        // ---- app_lifecycle.rs ----
        "Could not resolve current executable path." => (
            "Impossible de déterminer le chemin de l’exécutable actuel.",
            "Не удалось определить путь к текущему исполняемому файлу.",
            "无法解析当前可执行文件路径。",
        ),
        "Silent start with Windows (tray mode) enabled (HKCU\\Run)." => (
            "Démarrage discret avec Windows (zone de notification) activé (HKCU\\Run).",
            "Тихий запуск с Windows (в трее) включён (HKCU\\Run).",
            "已启用随 Windows 静默启动到托盘 (HKCU\\Run)。",
        ),
        "Start with Windows disabled." => (
            "Démarrage avec Windows désactivé.",
            "Запуск с Windows отключён.",
            "已禁用随 Windows 启动。",
        ),
        "Windows only." => ("Windows uniquement.", "Только для Windows.", "仅支持 Windows。"),
        "Invalid GitHub repository format — e.g. owner/core-optimizer" => (
            "Format de dépôt GitHub invalide — ex. owner/core-optimizer",
            "Неверный формат репозитория GitHub — напр. owner/core-optimizer",
            "GitHub 仓库格式无效 — 例如 owner/core-optimizer",
        ),
        "Update repository not configured yet — enter your GitHub 'owner/repo' to check latest releases in 1 click." => (
            "Dépôt de mise à jour non configuré — saisissez « owner/repo » GitHub pour vérifier les nouvelles versions en 1 clic.",
            "Репозиторий обновлений не задан — введите GitHub «owner/repo», чтобы проверять релизы в 1 клик.",
            "尚未配置更新仓库 — 请输入 GitHub 的 “owner/repo” 以一键检查新版本。",
        ),
        "Could not reach GitHub releases (check internet connection or repo name)." => (
            "Impossible de joindre GitHub Releases (vérifiez votre connexion Internet ou le nom du dépôt).",
            "Не удалось подключиться к релизам GitHub (проверьте интернет или имя репозитория).",
            "无法连接 GitHub 发布页（请检查网络连接或仓库名称）。",
        ),
        "Could not parse GitHub release response." => (
            "Impossible d’analyser la réponse de version GitHub.",
            "Не удалось обработать ответ GitHub о релизе.",
            "无法解析 GitHub 版本响应。",
        ),
        "No published release tag found in repository." => (
            "Aucune version publiée trouvée dans ce dépôt.",
            "В репозитории не найдено опубликованных релизов.",
            "该仓库中未找到已发布的版本标签。",
        ),
        "Only verified https://github.com/ release URLs can be opened." => (
            "Seules les URL de version https://github.com/ vérifiées peuvent être ouvertes.",
            "Открывать можно только проверенные ссылки релизов https://github.com/.",
            "仅允许打开经过验证的 https://github.com/ 发布链接。",
        ),
        "Opened release page in browser." => (
            "Page de version ouverte dans le navigateur.",
            "Страница релиза открыта в браузере.",
            "已在浏览器中打开发布页面。",
        ),
        "Could not launch browser." => (
            "Impossible de lancer le navigateur.",
            "Не удалось запустить браузер.",
            "无法启动浏览器。",
        ),

        // ---- app_uninstaller.rs ----
        "Core Optimizer (cannot force-remove itself)" => (
            "Core Optimizer (ne peut pas se supprimer lui-même)",
            "Core Optimizer (не может удалить сам себя)",
            "Core Optimizer（无法强制删除自身）",
        ),
        "System Runtime Component" => (
            "Composant d’exécution système",
            "Системный компонент среды выполнения",
            "系统运行库组件",
        ),
        "Hardware Driver (Force removal locked)" => (
            "Pilote matériel (suppression forcée verrouillée)",
            "Драйвер оборудования (принудительное удаление заблокировано)",
            "硬件驱动程序（已锁定强制删除）",
        ),
        "Windows System Component" => (
            "Composant système Windows",
            "Системный компонент Windows",
            "Windows 系统组件",
        ),
        "User" => ("Utilisateur", "Пользователь", "用户"),
        "Install Folder" => ("Dossier d’installation", "Папка установки", "安装目录"),
        "Start Menu" => ("Menu Démarrer", "Меню «Пуск»", "开始菜单"),
        "Start Menu (All Users)" => (
            "Menu Démarrer (tous les utilisateurs)",
            "Меню «Пуск» (все пользователи)",
            "开始菜单（所有用户）",
        ),
        "Registry Key" => ("Clé de registre", "Ключ реестра", "注册表项"),
        "Uninstall Registry Entry" => (
            "Entrée de désinstallation du registre",
            "Запись удаления в реестре",
            "卸载注册表条目",
        ),
        "Registry (HKCU)" => ("Registre (HKCU)", "Реестр (HKCU)", "注册表 (HKCU)"),
        "Registry (HKLM)" => ("Registre (HKLM)", "Реестр (HKLM)", "注册表 (HKLM)"),
        "Registry (HKLM 32-bit)" => (
            "Registre (HKLM 32 bits)",
            "Реестр (HKLM 32-бит)",
            "注册表 (HKLM 32位)",
        ),
        "No leftover files or registry entries found — completely clean!" => (
            "Aucun fichier ni entrée de registre résiduel trouvé — parfaitement propre !",
            "Остаточных файлов и записей реестра не найдено — всё чисто!",
            "未发现残留文件或注册表项，已彻底清理干净！",
        ),
        "Application not found in the installed list (may already be removed)." => (
            "Application introuvable dans la liste installée (peut-être déjà supprimée).",
            "Приложение не найдено в списке установленных (возможно, уже удалено).",
            "在已安装列表中未找到该应用（可能已被卸载）。",
        ),
        "Application not found." => ("Application introuvable.", "Приложение не найдено.", "未找到应用程序。"),
        "Core Optimizer cannot uninstall itself while running." => (
            "Core Optimizer ne peut pas se désinstaller pendant qu’il fonctionne.",
            "Core Optimizer не может удалить себя во время работы.",
            "Core Optimizer 运行时无法卸载自身。",
        ),
        "Invalid Store package name." => (
            "Nom de paquet Microsoft Store invalide.",
            "Недопустимое имя пакета Store.",
            "无效的商店应用包名称。",
        ),
        "No uninstaller command found for this app. You can use 'Force Remove'." => (
            "Aucune commande de désinstallation trouvée. Vous pouvez utiliser « Suppression forcée ».",
            "Команда удаления не найдена. Вы можете использовать «Принудительное удаление».",
            "未找到该应用的卸载命令，可使用“强制删除”。",
        ),
        "Could not start uninstaller (may be canceled or broken). You can use 'Force Remove'." => (
            "Impossible de lancer le désinstalleur (annulé ou endommagé). Utilisez « Suppression forcée ».",
            "Не удалось запустить деинсталлятор (отменён или повреждён). Можно использовать «Принудительное удаление».",
            "无法启动卸载程序（可能被取消或已损坏），可使用“强制删除”。",
        ),
        "Uninstaller finished or was canceled. Remaining items are listed below." => (
            "Désinstalleur terminé ou annulé. Les éléments restants sont listés ci-dessous.",
            "Деинсталлятор завершил работу или был отменён. Оставшиеся элементы перечислены ниже.",
            "卸载程序已结束或被取消，下方列出了检测到的残留项。",
        ),
        "App uninstalled! Detected leftovers are listed below." => (
            "Application désinstallée ! Les résidus détectés sont listés ci-dessous.",
            "Программа удалена! Найденные остатки показаны ниже.",
            "应用已卸载！下方列出了检测到的残留项。",
        ),
        "Selected items could not be deleted (admin prompt canceled or files in use)." => (
            "Impossible de supprimer les éléments sélectionnés (UAC annulé ou fichiers utilisés).",
            "Не удалось удалить выбранные элементы (отменён UAC или файлы заняты).",
            "无法删除所选项目（管理员授权已取消或文件正在使用中）。",
        ),

        // ---- backup_manager.rs ----
        "Backup snapshot not found." => (
            "Instantané de sauvegarde introuvable.",
            "Снимок резервной копии не найден.",
            "未找到备份快照。",
        ),
        "Power Plan" => ("Plan d’alimentation", "Схема питания", "电源计划"),
        "Game Mode" => ("Mode Jeu", "Игровой режим", "游戏模式"),
        "Visual Effects" => ("Effets visuels", "Визуальные эффекты", "视觉效果"),
        "Auto/DHCP" => ("Auto/DHCP", "Авто/DHCP", "自动/DHCP"),
        "Hibernation (hiberfil.sys)" => (
            "Mise en veille prolongée (hiberfil.sys)",
            "Гибернация (hiberfil.sys)",
            "休眠文件 (hiberfil.sys)",
        ),
        "System settings" => ("Paramètres système", "Системные настройки", "系统设置"),
        "No active mode baseline to restore (system is already in original state)." => (
            "Aucune base d’origine active à restaurer (le système est déjà dans son état initial).",
            "Нет активной исходной точки восстановления (система уже в исходном состоянии).",
            "没有可恢复的活动模式基线（系统已处于初始状态）。",
        ),
        "System is already restored to original settings." => (
            "Le système est déjà restauré à ses paramètres d’origine.",
            "Исходные настройки системы уже восстановлены.",
            "系统已恢复到原始设置。",
        ),
        "Original Power Plan" => (
            "Plan d’alimentation d’origine",
            "Исходная схема питания",
            "原始电源计划",
        ),
        "All system settings" => (
            "Tous les paramètres système",
            "Все системные настройки",
            "全部系统设置",
        ),
        "Residual File Cleanup" => (
            "Nettoyage des fichiers résiduels",
            "Очистка остаточных файлов",
            "残留文件清理",
        ),
        "Cleanup backup not found or already purged." => (
            "Sauvegarde de nettoyage introuvable ou déjà supprimée.",
            "Резервная копия очистки не найдена или уже удалена.",
            "未找到清理备份或已被清除。",
        ),
        "Failed to read backup manifest." => (
            "Échec de lecture du manifeste de sauvegarde.",
            "Не удалось прочитать манифест резервной копии.",
            "无法读取备份清单。",
        ),
        "Cleanup backup permanently purged and space reclaimed." => (
            "Sauvegarde de nettoyage définitivement supprimée et espace libéré.",
            "Резервная копия очистки безвозвратно удалена, место освобождено.",
            "已永久删除清理备份并释放空间。",
        ),

        // ---- capsules.rs ----
        "Unknown" => ("Inconnu", "Неизвестно", "未知"),
        "Background RAM" => ("RAM d’arrière-plan", "Фоновая ОЗУ", "后台内存"),
        "Background RAM Relief" => (
            "Allègement de la RAM d’arrière-plan",
            "Разгрузка фоновой ОЗУ",
            "后台内存释放",
        ),
        "Background helpers active" => (
            "Assistants d’arrière-plan actifs",
            "Фоновые службы активны",
            "后台进程运行中",
        ),
        "Trim idle background helper memory" => (
            "Libérer la mémoire des assistants inactifs",
            "Сжать память простаивающих фоновых служб",
            "释放闲置后台辅助进程内存",
        ),
        "Frees idle memory from background helpers without closing apps (never touches games, Discord, OBS, or Power Plan)." => (
            "Libère la mémoire inutilisée sans fermer vos applis (ne touche jamais aux jeux, Discord, OBS ni au plan d’alimentation).",
            "Освобождает неиспользуемую память без закрытия программ (не трогает игры, Discord, OBS и схему питания).",
            "不关闭应用即可释放闲置后台内存（绝不触碰游戏、Discord、OBS 及电源计划）。",
        ),
        "Active Windows Power Plan" => (
            "Plan d’alimentation Windows actif",
            "Активная схема питания Windows",
            "当前 Windows 电源计划",
        ),
        "Optional (Requires Approval)" => (
            "Facultatif (approbation requise)",
            "Необязательно (требует подтверждения)",
            "可选（需您确认）",
        ),
        "Leave unchecked to keep your custom Power Plan untouched. Enabling High Performance may increase fan speed. Your original plan is always backed up." => (
            "Laissez décoché pour conserver votre plan d’alimentation personnalisé intact. Le mode Hautes performances peut accélérer les ventilateurs. Votre plan d’origine est toujours sauvegardé.",
            "Оставьте снятым, чтобы не менять вашу схему питания. «Высокая производительность» может повысить обороты вентиляторов. Исходная схема всегда сохраняется.",
            "保持未勾选可保留您的自定义电源计划。启用“高性能”可能会提高风扇转速。您的原始电源计划始终会自动备份。",
        ),
        "Windows Game Mode" => ("Mode Jeu Windows", "Игровой режим Windows", "Windows 游戏模式"),
        "Enabled" => ("Activé", "Включено", "已启用"),
        "Disabled" => ("Désactivé", "Отключено", "已禁用"),
        "Background Recording (Game DVR)" => (
            "Enregistrement en arrière-plan (Game DVR)",
            "Фоновая запись видео (Game DVR)",
            "后台视频录制 (Game DVR)",
        ),
        "Low latency (animations off)" => (
            "Faible latence (animations désactivées)",
            "Низкая задержка (анимации выкл.)",
            "低延迟（关闭动画）",
        ),
        "Reduced desktop compositor overhead" => (
            "Charge du compositeur de bureau réduite",
            "Снижена нагрузка композитора рабочего стола",
            "降低桌面合成器开销",
        ),
        "Standard desktop visuals" => (
            "Effets visuels standard du bureau",
            "Стандартные визуальные эффекты",
            "标准桌面视觉效果",
        ),
        "Standard desktop visual fluidity" => (
            "Fluidité visuelle standard du bureau",
            "Стандартная плавность интерфейса",
            "标准桌面视觉流畅度",
        ),
        "Transparency & Window Animations" => (
            "Transparence et animations de fenêtres",
            "Прозрачность и анимации окон",
            "透明效果与窗口动画",
        ),
        "Standard (On)" => ("Standard (Activé)", "Стандарт (Вкл.)", "标准（开启）"),
        "Reduced (Off)" => ("Réduit (Désactivé)", "Снижено (Выкл.)", "精简（关闭）"),
        "Process Priority" => ("Priorité des processus", "Приоритет процессов", "进程优先级"),
        "Custom App CPU Priority" => (
            "Priorité CPU d’application personnalisée",
            "Приоритет ЦП для выбранных приложений",
            "自定义应用 CPU 优先级",
        ),
        "No apps selected" => ("Aucune appli sélectionnée", "Приложения не выбраны", "未选择应用"),
        "Selected apps → Above Normal" => (
            "Applis sélectionnées → Supérieure à la normale",
            "Выбранные приложения → Выше среднего",
            "所选应用 → 高于正常",
        ),
        "Selection Needed" => ("Sélection requise", "Требуется выбор", "需要选择"),
        "Applied to running matching processes for the session." => (
            "Appliqué aux processus correspondants actifs pour cette session.",
            "Применяется к запущенным подходящим процессам в текущей сессии.",
            "应用于当前会话中正在运行的匹配进程。",
        ),
        "ABOVE_NORMAL CPU Priority" => (
            "Priorité CPU SUPÉRIEURE À LA NORMALE",
            "Приоритет ЦП ВЫШЕ СРЕДНЕГО",
            "高于正常 CPU 优先级",
        ),
        "DNS Cache" => ("Cache DNS", "Кэш DNS", "DNS 缓存"),
        "Recently flushed" => ("Récemment vidé", "Недавно очищен", "最近已刷新"),
        "Cached entries" => ("Entrées en cache", "Кэшированные записи", "已缓存记录"),
        "Flushed (flushdns)" => ("Vidé (flushdns)", "Очищен (flushdns)", "已刷新 (flushdns)"),
        "Safe network cache refresh — does not disconnect." => (
            "Actualisation sûre du cache réseau — ne coupe pas la connexion.",
            "Безопасное обновление сетевого кэша — без разрыва соединения.",
            "安全刷新网络缓存 — 不会断开连接。",
        ),
        "Temp Cache" => ("Cache temporaire", "Временный кэш", "临时缓存"),
        "Temporary Files Cleanup" => (
            "Nettoyage des fichiers temporaires",
            "Очистка временных файлов",
            "临时文件清理",
        ),
        "Clean (< 1 MB)" => ("Propre (< 1 Mo)", "Чисто (< 1 МБ)", "干净（< 1 MB）"),
        "No change needed" => ("Aucune modification requise", "Изменения не требуются", "无需更改"),
        "Cleaned with reversible backup" => (
            "Nettoyé avec sauvegarde réversible",
            "Очищено с обратимой резервной копией",
            "已清理并创建可恢复备份",
        ),
        "Files are backed up before removal and can be restored anytime." => (
            "Les fichiers sont sauvegardés avant suppression et restaurables à tout moment.",
            "Файлы сохраняются перед удалением и могут быть восстановлены в любой момент.",
            "删除前会先备份文件，随时可以还原。",
        ),
        "100% Reversible — Automatic Snapshot + Reversible Cache Vault created before changes." => (
            "100 % réversible — Instantané automatique + coffre de cache réversible créés avant toute modification.",
            "100% обратимо — перед изменениями создаётся автоснимок и обратимое хранилище кэша.",
            "100% 可恢复 — 更改前会自动创建系统快照与可还原缓存库。",
        ),
        "Cache" => ("Cache", "Кэш", "缓存"),
        "Gaming Mode" => ("Mode Jeu", "Игровой режим", "游戏模式"),
        "Balanced Mode" => ("Mode Équilibré", "Сбалансированный режим", "平衡模式"),
        "Work & Creator Mode" => (
            "Mode Travail et Création",
            "Режим работы и творчества",
            "工作与创作模式",
        ),
        "Custom Apps Mode" => (
            "Mode Applications personnalisées",
            "Режим пользовательских приложений",
            "自定义应用模式",
        ),
        "DNS Cache → Flushed" => ("Cache DNS → Vidé", "Кэш DNS → Очищен", "DNS 缓存 → 已刷新"),
        "Power Plan → High Performance" => (
            "Plan d’alimentation → Hautes performances",
            "Схема питания → Высокая производительность",
            "电源计划 → 高性能",
        ),
        "Windows Game Mode → On" => (
            "Mode Jeu Windows → Activé",
            "Игровой режим Windows → Вкл.",
            "Windows 游戏模式 → 开启",
        ),
        "Xbox Game DVR → Off" => (
            "Xbox Game DVR → Désactivé",
            "Xbox Game DVR → Выкл.",
            "Xbox Game DVR → 关闭",
        ),
        "Visual Effects → Low Latency" => (
            "Effets visuels → Faible latence",
            "Визуальные эффекты → Низкая задержка",
            "视觉效果 → 低延迟",
        ),
        "Power Plan → Balanced" => (
            "Plan d’alimentation → Équilibré",
            "Схема питания → Сбалансированная",
            "电源计划 → 平衡",
        ),
        "Visual Effects → Standard" => (
            "Effets visuels → Standard",
            "Визуальные эффекты → Стандарт",
            "视觉效果 → 标准",
        ),
        "Visual Effects → Crisp Standard" => (
            "Effets visuels → Standard net",
            "Визуальные эффекты → Чёткий стандарт",
            "视觉效果 → 清晰标准",
        ),
        "Cache Cleanup" => ("Nettoyage du cache", "Очистка кэша", "缓存清理"),
        "Vaulted ✓" => ("Sauvegardé ✓", "В хранилище ✓", "已备份 ✓"),
        "Cached" => ("En cache", "В кэше", "已缓存"),
        "Flushed ✓" => ("Vidé ✓", "Очищено ✓", "已刷新 ✓"),
        "Caches & Temp Files" => (
            "Caches et fichiers temporaires",
            "Кэш и временные файлы",
            "缓存与临时文件",
        ),
        "Ready to scan" => ("Prêt à analyser", "Готово к сканированию", "准备扫描"),
        "Unnecessary Files" => ("Fichiers inutiles", "Ненужные файлы", "冗余文件"),
        "Power, Game Mode & Game DVR" => (
            "Alimentation, Mode Jeu et Game DVR",
            "Питание, Игровой режим и Game DVR",
            "电源、游戏模式与 Game DVR",
        ),
        "Pending check" => ("Vérification en attente", "Ожидает проверки", "待检查"),
        "Background Bloat & Services" => (
            "Charge d’arrière-plan et services",
            "Фоновая нагрузка и службы",
            "后台冗余与服务",
        ),
        "Drivers & Security" => ("Pilotes et sécurité", "Драйверы и безопасность", "驱动与安全"),
        "Clean ✓" => ("Propre ✓", "Чисто ✓", "干净 ✓"),
        "Optimal ✓" => ("Optimal ✓", "Оптимально ✓", "最佳 ✓"),
        "Defender Active ✓" => ("Defender actif ✓", "Defender активен ✓", "Defender 已开启 ✓"),
        "Defender Off !" => ("Defender désactivé !", "Defender выкл. !", "Defender 已关闭！"),
        "⚡ 1-Minute Quick Health Fix" => (
            "⚡ Correction rapide en 1 minute",
            "⚡ Быстрое оздоровление за 1 минуту",
            "⚡ 1 分钟快速健康修复",
        ),
        "Game Mode ON + Game DVR OFF + DNS Flushed" => (
            "Mode Jeu ACTIVÉ + Game DVR DÉSACTIVÉ + DNS vidé",
            "Игровой режим ВКЛ + Game DVR ВЫКЛ + DNS очищен",
            "游戏模式开启 + Game DVR 关闭 + DNS 已刷新",
        ),
        "Quick health fix complete — system already clean." => (
            "Correction rapide terminée — le système est déjà propre.",
            "Быстрая проверка завершена — система уже в порядке.",
            "快速修复完成 — 系统已处于良好状态。",
        ),
        "⚠ Project Folder — Check First" => (
            "⚠ Dossier de projet — Vérifiez d’abord",
            "⚠ Папка проекта — проверьте сначала",
            "⚠ 项目文件夹 — 请先确认",
        ),
        "This copy resides inside a project or media asset directory." => (
            "Cette copie se trouve dans un dossier de projet ou de ressources multimédias.",
            "Эта копия находится внутри папки проекта или медиаресурсов.",
            "此副本位于项目或媒体素材目录中。",
        ),
        "Verify no project references this path before deleting." => (
            "Vérifiez qu’aucun projet n’utilise ce chemin avant de supprimer.",
            "Перед удалением убедитесь, что ни один проект не ссылается на этот путь.",
            "删除前请确认没有项目引用此路径。",
        ),
        "✓ Safe to Delete" => ("✓ Suppression sûre", "✓ Безопасно удалить", "✓ 可安全删除"),
        "Filename matches a re-download or copy pattern." => (
            "Le nom du fichier correspond à un téléchargement répété ou une copie.",
            "Имя файла соответствует повторной загрузке или копии.",
            "文件名符合重复下载或副本命名特征。",
        ),
        "Safe to move to Recycle Bin while keeping original." => (
            "Peut être déplacé vers la Corbeille tout en conservant l’original.",
            "Можно безопасно переместить в Корзину, сохранив оригинал.",
            "可安全移至回收站并保留原始文件。",
        ),
        "Original is filed elsewhere while copies remain in Downloads." => (
            "L’original est rangé ailleurs tandis que des copies restent dans Téléchargements.",
            "Оригинал хранится в другом месте, а копии остались в «Загрузках».",
            "原始文件已保存在其他位置，下载目录中留有副本。",
        ),
        "Safe to recycle copies in Downloads." => (
            "Les copies dans Téléchargements peuvent être envoyées à la Corbeille.",
            "Копии в «Загрузках» можно безопасно переместить в Корзину.",
            "可安全将下载目录中的副本移至回收站。",
        ),
        "✓ Exact Duplicate (Safe)" => (
            "✓ Doublon exact (sûr)",
            "✓ Точный дубликат (безопасно)",
            "✓ 完全重复文件（安全）",
        ),
        "SHA-256 content hash is 100% identical to original." => (
            "L’empreinte SHA-256 du contenu est 100 % identique à l’original.",
            "Хэш содержимого SHA-256 на 100% совпадает с оригиналом.",
            "SHA-256 内容哈希与原文件 100% 一致。",
        ),
        "Can be safely moved to Recycle Bin." => (
            "Peut être déplacé en toute sécurité vers la Corbeille.",
            "Можно безопасно переместить в Корзину.",
            "可安全移至回收站。",
        ),
        "Safely Clean C: Caches & Temp Files" => (
            "Nettoyer en sécurité les caches et temporaires de C:",
            "Безопасно очистить кэш и временные файлы на C:",
            "安全清理 C 盘缓存与临时文件",
        ),
        "Scan non-cookie temp and cache files on C:." => (
            "Analyse les fichiers temporaires et caches (hors cookies) sur C:.",
            "Сканирует временные файлы и кэш (без cookie) на диске C:.",
            "扫描 C 盘上非 Cookie 的临时文件与缓存。",
        ),
        "Move files to the Reversible Vault without permanent deletion." => (
            "Déplace les fichiers vers le coffre réversible sans suppression définitive.",
            "Перемещает файлы в обратимое хранилище без безвозвратного удаления.",
            "将文件移至可还原备份库，不会永久删除。",
        ),
        "Documents folder untouched; 1-click reversible." => (
            "Dossier Documents intact ; réversible en 1 clic.",
            "Папка «Документы» не затрагивается; откат в 1 клик.",
            "不触碰个人文档文件夹，支持一键撤销。",
        ),
        "Move Safe Duplicates to Recycle Bin" => (
            "Déplacer les doublons sûrs vers la Corbeille",
            "Переместить безопасные дубликаты в Корзину",
            "将安全重复文件移至回收站",
        ),
        "Move only safe exact SHA-256 duplicates to Recycle Bin." => (
            "Déplace uniquement les doublons exacts SHA-256 vers la Corbeille.",
            "Перемещает в Корзину только точные безопасные дубликаты SHA-256.",
            "仅将安全且 SHA-256 完全一致的重复文件移至回收站。",
        ),
        "Project folders protected; recoverable from Recycle Bin." => (
            "Dossiers de projets protégés ; récupérable depuis la Corbeille.",
            "Папки проектов защищены; можно восстановить из Корзины.",
            "项目文件夹受保护，可从回收站恢复。",
        ),
        "Clean Old Downloaded Installers" => (
            "Nettoyer les anciens installateurs téléchargés",
            "Очистить старые загруженные установщики",
            "清理旧的下载安装包",
        ),
        "Move 30+ day installed setups and 60+ day archives to Recycle Bin." => (
            "Déplace les installateurs de 30+ jours et archives de 60+ jours vers la Corbeille.",
            "Перемещает установщики старше 30 дней и архивы старше 60 дней в Корзину.",
            "将超过 30 天的已安装程序和 60 天以上的归档文件移至回收站。",
        ),
        "Recent (14d) files and project archives are protected." => (
            "Les fichiers récents (14 j) et archives de projets sont protégés.",
            "Недавние файлы (14 дн.) и архивы проектов защищены.",
            "最近 14 天内的文件与项目归档受保护。",
        ),
        "Disable Non-Essential Startup Entries" => (
            "Désactiver les entrées de démarrage non essentielles",
            "Отключить необязательные элементы автозагрузки",
            "禁用非必需的开机启动项",
        ),
        "Backup and disable non-essential HKCU Run entries while protecting Defender & drivers." => (
            "Sauvegarde et désactive les entrées HKCU Run non essentielles tout en protégeant Defender et les pilotes.",
            "Резервирует и отключает необязательные записи HKCU Run, защищая Defender и драйверы.",
            "备份并禁用非必需的 HKCU Run 启动项，同时保护 Defender 与驱动程序。",
        ),
        "1-click restore via automatic Snapshot." => (
            "Restauration en 1 clic via instantané automatique.",
            "Восстановление в 1 клик из автоматического снимка.",
            "可通过自动快照一键恢复。",
        ),
        "Trim WebView2 & Widgets Memory" => (
            "Alléger la mémoire WebView2 et Widgets",
            "Снизить расход памяти WebView2 и виджетов",
            "精简 WebView2 与小组件内存占用",
        ),
        "Backup and disable Windows Widgets taskbar setting." => (
            "Sauvegarde et désactive le réglage des Widgets Windows dans la barre des tâches.",
            "Резервирует и отключает виджеты Windows на панели задач.",
            "备份并关闭任务栏上的 Windows 小组件设置。",
        ),
        "Trim background WebView2 / Widgets working sets." => (
            "Allège la mémoire de travail des processus WebView2 / Widgets en arrière-plan.",
            "Сжимает рабочие наборы фоновых процессов WebView2 и виджетов.",
            "释放后台 WebView2 与小组件进程的工作集内存。",
        ),
        "Reversible via automatic Snapshot." => (
            "Réversible via instantané automatique.",
            "Обратимо через автоматический снимок.",
            "可通过自动快照恢复。",
        ),
        "Background Memory & Cache Optimization" => (
            "Optimisation mémoire et cache d’arrière-plan",
            "Оптимизация фоновой памяти и кэша",
            "后台内存与缓存优化",
        ),
        "Trim non-system background process working sets (EmptyWorkingSet)." => (
            "Allège la mémoire des processus d’arrière-plan non système (EmptyWorkingSet).",
            "Очищает рабочие наборы несистемных фоновых процессов (EmptyWorkingSet).",
            "释放非系统后台进程的工作集内存 (EmptyWorkingSet)。",
        ),
        "Does not close running apps; safe." => (
            "Ne ferme aucune application en cours ; sans danger.",
            "Не закрывает запущенные программы; безопасно.",
            "不会关闭正在运行的应用，安全可靠。",
        ),
        "Finding Cleanup" => ("Nettoyage des résultats", "Очистка находок", "扫描项清理"),
        "Duplicate Cleanup" => ("Nettoyage des doublons", "Очистка дубликатов", "重复文件清理"),
        "Downloads Lifecycle Cleanup" => (
            "Nettoyage des anciens téléchargements",
            "Очистка старых загрузок",
            "旧下载文件清理",
        ),
        "🚀 Startup Apps Optimization" => (
            "🚀 Optimisation des applications au démarrage",
            "🚀 Оптимизация автозагрузки",
            "🚀 开机启动应用优化",
        ),
        "No non-essential HKCU startup entries to disable." => (
            "Aucune entrée de démarrage HKCU non essentielle à désactiver.",
            "Нет необязательных записей автозагрузки HKCU для отключения.",
            "没有可禁用的非必需 HKCU 启动项。",
        ),
        "Sent command to enable Windows Defender real-time protection." => (
            "Commande envoyée pour activer la protection en temps réel Windows Defender.",
            "Отправлена команда включения защиты Windows Defender в реальном времени.",
            "已发送开启 Windows Defender 实时保护的指令。",
        ),
        "Dev Cache Cleanup" => (
            "Nettoyage des caches développeur",
            "Очистка кэшей разработчика",
            "开发者缓存清理",
        ),
        "No active auto-capsule snapshot to revert." => (
            "Aucun instantané de mode automatique actif à restaurer.",
            "Нет активного снимка авто-режима для отката.",
            "没有可还原的活动自动模式快照。",
        ),

        // ---- desktop.rs ----
        "Show Core Optimizer" => ("Afficher Core Optimizer", "Показать Core Optimizer", "显示 Core Optimizer"),
        "Quick Health Scan" => (
            "Analyse rapide du système",
            "Быстрая проверка системы",
            "快速健康扫描",
        ),
        "Live Anomaly Guard" => (
            "Surveillance des anomalies en direct",
            "Контроль аномалий в реальном времени",
            "实时异常守护",
        ),
        "Start with Windows (Background)" => (
            "Démarrer avec Windows (arrière-plan)",
            "Запускать с Windows (в фоне)",
            "随 Windows 启动（后台）",
        ),
        "Send Test Alert (Bottom-Right)" => (
            "Envoyer une alerte test (bas-droite)",
            "Отправить тест-уведомление (справа внизу)",
            "发送测试通知（右下角）",
        ),
        "Exit" => ("Quitter", "Выход", "退出"),
        "Live Anomaly Guard Active (Test)" => (
            "Surveillance des anomalies active (Test)",
            "Контроль аномалий активен (Тест)",
            "实时异常守护已激活（测试）",
        ),
        "Native Windows bottom-right alerts are active! Click this notification to inspect." => (
            "Les notifications Windows natives en bas à droite sont actives ! Cliquez ici pour inspecter.",
            "Системные уведомления Windows справа внизу активны! Нажмите для просмотра.",
            "Windows 原生右下角实时警报已激活！点击此通知即可查看详情。",
        ),

        // ---- diag_report.rs ----
        "Core Optimizer — System & Diagnostics Report" => (
            "Core Optimizer — Rapport système et diagnostic",
            "Core Optimizer — Системный и диагностический отчёт",
            "Core Optimizer — 系统与诊断报告",
        ),
        "Generated" => ("Généré le", "Создано", "生成时间"),
        "Version" => ("Version", "Версия", "版本"),
        "Privacy" => ("Confidentialité", "Конфиденциальность", "隐私保护"),
        "Username, hostname, LAN IP, email & SID redacted" => (
            "Nom d’utilisateur, nom d’hôte, IP locale, e-mail et SID masqués",
            "Имя пользователя, имя ПК, локальный IP, email и SID скрыты",
            "已自动隐藏用户名、主机名、局域网 IP、邮箱与 SID",
        ),
        "Hardware & OS" => ("Matériel et OS", "Оборудование и ОС", "硬件与操作系统"),
        "Motherboard" => ("Carte mère", "Материнская плата", "主板"),
        "Active Capsule" => ("Mode actif", "Активный режим", "当前模式"),
        "None" => ("Aucun", "Нет", "无"),
        "Live Resource & Thermal Snapshot" => (
            "Instantané ressources et températures en direct",
            "Текущие показатели ресурсов и температур",
            "实时资源与温度快照",
        ),
        "Temp" => ("Temp.", "Темп.", "温度"),
        "Power" => ("Puissance", "Питание", "功耗"),
        "Storage & SSD S.M.A.R.T. Health" => (
            "Stockage et santé SSD S.M.A.R.T.",
            "Хранилище и здоровье SSD S.M.A.R.T.",
            "存储与 SSD S.M.A.R.T. 健康状态",
        ),
        "life left" => ("durée de vie restante", "остаток ресурса", "剩余寿命"),
        "free" => ("libre", "свободно", "可用"),
        "used" => ("utilisé", "занято", "已用"),
        "Startup Apps & Scheduled Tasks" => (
            "Applications au démarrage et tâches planifiées",
            "Автозагрузка и планировщик задач",
            "启动应用与计划任务",
        ),
        "Total" => ("Total", "Всего", "总计"),
        "enabled" => ("activé(s)", "включено", "已启用"),
        "disabled" => ("désactivé(s)", "отключено", "已禁用"),
        "High Impact" => ("Impact élevé", "Высокое влияние", "高影响"),
        "Enabled high-impact items" => (
            "Éléments actifs à impact élevé",
            "Активные элементы с высоким влиянием",
            "已启用的高影响项",
        ),
        "Windows Error Center (Last 7 Days)" => (
            "Centre d’erreurs Windows (7 derniers jours)",
            "Центр ошибок Windows (за 7 дней)",
            "Windows 错误中心（最近 7 天）",
        ),
        "Stability Score" => ("Score de stabilité", "Индекс стабильности", "稳定性评分"),
        "Critical" => ("Critique", "Критические", "严重"),
        "Warnings" => ("Avertissements", "Предупреждения", "警告"),
        "Verdict" => ("Verdict", "Итог", "结论"),
        "No critical system or driver errors detected in the last 7 days." => (
            "Aucune erreur système ou pilote critique détectée au cours des 7 derniers jours.",
            "Критических ошибок системы или драйверов за последние 7 дней не обнаружено.",
            "最近 7 天内未检测到严重系统或驱动程序错误。",
        ),
        "Windows username & profile paths" => (
            "Nom d’utilisateur Windows et chemins de profil",
            "Имя пользователя Windows и пути профиля",
            "Windows 用户名与个人资料路径",
        ),
        "Computer name (Hostname)" => (
            "Nom de l’ordinateur (Hostname)",
            "Имя компьютера (Hostname)",
            "计算机名 (Hostname)",
        ),
        "Private LAN IP addresses" => (
            "Adresses IP privées du réseau local",
            "Локальные IP-адреса сети",
            "私有局域网 IP 地址",
        ),
        "Email addresses & Windows SID" => (
            "Adresses e-mail et SID Windows",
            "Адреса электронной почты и Windows SID",
            "电子邮箱地址与 Windows SID",
        ),

        // ---- ecoqos.rs ----
        "Games, Anti-Cheat (Vanguard/EAC/VAC), and Discord/OBS are always protected." => (
            "Les jeux, les anti-triches (Vanguard/EAC/VAC) ainsi que Discord et OBS sont toujours protégés.",
            "Игры, античиты (Vanguard/EAC/VAC), Discord и OBS всегда защищены.",
            "游戏、反作弊程序 (Vanguard/EAC/VAC) 以及 Discord/OBS 始终受保护。",
        ),
        "Auto EcoQoS → No background helper processes needed throttling" => (
            "EcoQoS auto → Aucun processus d’arrière-plan à limiter",
            "Авто EcoQoS → Фоновые процессы не требуют ограничения",
            "自动 EcoQoS → 暂无需要限流的后台辅助进程",
        ),
        "EcoQoS state cleared (previously throttled processes exited or already normal)." => (
            "État EcoQoS réinitialisé (processus déjà fermés ou revenus à la normale).",
            "Состояние EcoQoS сброшено (ранее ограниченные процессы уже закрыты или в норме).",
            "已清除 EcoQoS 状态（先前受限的进程已退出或恢复正常）。",
        ),

        // ---- network_quality.rs ----
        "Unreachable" => ("Injoignable", "Недоступен", "无法连接"),
        "Target did not respond to ICMP echo probes." => (
            "La cible n’a pas répondu aux requêtes ICMP.",
            "Цель не ответила на ICMP-запросы.",
            "目标服务器未响应 ICMP 探测包。",
        ),
        "High Latency / Unstable" => (
            "Latence élevée / Instable",
            "Высокая задержка / Нестабильно",
            "高延迟 / 不稳定",
        ),
        "Moderate (Acceptable)" => ("Modéré (Acceptable)", "Средне (Приемлемо)", "一般（可接受）"),
        "Excellent (Gaming Ready)" => (
            "Excellent (Prêt pour le jeu)",
            "Отлично (Готово к играм)",
            "极佳（适合游戏）",
        ),
        "Excellent (No Bufferbloat)" => (
            "Excellent (Aucun bufferbloat)",
            "Отлично (Без bufferbloat)",
            "极佳（无缓冲膨胀）",
        ),
        "Very Good (Minimal Swell)" => (
            "Très bon (Hausse minimale)",
            "Очень хорошо (Минимальный рост)",
            "很好（轻微上升）",
        ),
        "Good (Slight Swell)" => (
            "Bon (Légère hausse)",
            "Хорошо (Небольшой рост)",
            "良好（小幅上升）",
        ),
        "Moderate Bufferbloat" => (
            "Bufferbloat modéré",
            "Умеренный bufferbloat",
            "中度缓冲膨胀",
        ),
        "High Bufferbloat" => ("Bufferbloat élevé", "Высокий bufferbloat", "高度缓冲膨胀"),
        "Severe Bufferbloat" => ("Bufferbloat sévère", "Сильный bufferbloat", "严重缓冲膨胀"),
        "Unavailable" => ("Indisponible", "Недоступно", "不可用"),
        "No valid target IP available." => (
            "Aucune adresse IP cible valide disponible.",
            "Нет доступного целевого IP-адреса.",
            "没有可用的有效目标 IP。",
        ),
        "No ICMP responses were received during the load test." => (
            "Aucune réponse ICMP reçue pendant le test de charge.",
            "Во время нагрузочного теста не получено ни одного ICMP-ответа.",
            "负载测试期间未收到任何 ICMP 响应。",
        ),
        "Fastest #1" => ("Le plus rapide #1", "Самый быстрый #1", "最快 #1"),
        "#2 Fastest" => ("2e plus rapide", "2-й по скорости", "第 2 快"),
        "Offline" => ("Hors ligne", "Офлайн", "离线"),
        "Bufferbloat could not be measured because no server responded." => (
            "Impossible de mesurer le bufferbloat car aucun serveur n’a répondu.",
            "Не удалось измерить bufferbloat, так как ни один сервер не ответил.",
            "由于没有服务器响应，无法测量缓冲膨胀。",
        ),
        "TCP ACK Frequency (Immediate ACK)" => (
            "Fréquence TCP ACK (ACK immédiat)",
            "Частота TCP ACK (мгновенный ACK)",
            "TCP ACK 频率（立即确认）",
        ),
        "Disable Nagle Algorithm" => (
            "Désactiver l’algorithme de Nagle",
            "Отключить алгоритм Нейгла",
            "禁用 Nagle 算法",
        ),
        "Network Throttling Index (MMCSS)" => (
            "Indice de limitation réseau (MMCSS)",
            "Индекс ограничения сети (MMCSS)",
            "网络限流指数 (MMCSS)",
        ),
        "System Responsiveness (MMCSS)" => (
            "Réactivité système (MMCSS)",
            "Отзывчивость системы (MMCSS)",
            "系统响应度 (MMCSS)",
        ),
        "TCP/IP registry tweaks are only supported on Windows." => (
            "Les réglages registre TCP/IP sont uniquement pris en charge sur Windows.",
            "Твики реестра TCP/IP поддерживаются только в Windows.",
            "仅在 Windows 上支持 TCP/IP 注册表优化。",
        ),
        "Administrator (UAC) approval was cancelled for TCP/IP change." => (
            "L’autorisation administrateur (UAC) pour le réglage TCP/IP a été annulée.",
            "Запрос прав администратора (UAC) для настройки TCP/IP отменён.",
            "已取消 TCP/IP 更改的管理员 (UAC) 授权。",
        ),
        "Could not verify TCP/IP registry update — UAC prompt may have been declined." => (
            "Impossible de vérifier la mise à jour registre TCP/IP — l’invite UAC a peut-être été refusée.",
            "Не удалось подтвердить обновление реестра TCP/IP — возможно, запрос UAC был отклонён.",
            "无法验证 TCP/IP 注册表更新 — UAC 提示可能已被拒绝。",
        ),
        "Could not read active network adapter GUID." => (
            "Impossible de lire le GUID de la carte réseau active.",
            "Не удалось прочитать GUID активного сетевого адаптера.",
            "无法读取当前活动网卡的 GUID。",
        ),
        "No registry keys found in network snapshot." => (
            "Aucune clé de registre trouvée dans l’instantané réseau.",
            "В сетевом снимке не найдены ключи реестра.",
            "网络快照中未找到注册表项。",
        ),
        "No valid network registry entries found." => (
            "Aucune entrée de registre réseau valide trouvée.",
            "Допустимые сетевые записи реестра не найдены.",
            "未找到有效的网络注册表条目。",
        ),
        "Previous TCP/IP network registry snapshot restored cleanly." => (
            "L’instantané registre réseau TCP/IP précédent a été restauré proprement.",
            "Предыдущий снимок сетевых настроек TCP/IP успешно восстановлен.",
            "已顺利还原先前的 TCP/IP 网络注册表快照。",
        ),
        "Restored Windows default TCP/IP network settings." => (
            "Paramètres réseau TCP/IP Windows par défaut restaurés.",
            "Восстановлены стандартные сетевые настройки TCP/IP Windows.",
            "已恢复 Windows 默认 TCP/IP 网络设置。",
        ),
        "Global Anycast" => ("Anycast mondial", "Глобальный Anycast", "全球任播"),
        "Global Security Anycast" => (
            "Anycast sécurité mondial",
            "Глобальный защищённый Anycast",
            "全球安全任播",
        ),
        "Europe / Global Anycast" => (
            "Europe / Anycast mondial",
            "Европа / Глобальный Anycast",
            "欧洲 / 全球任播",
        ),
        "Europe / Global Backbone" => (
            "Europe / Dorsale mondiale",
            "Европа / Глобальная магистраль",
            "欧洲 / 全球骨干网",
        ),

        // ---- routes.rs ----
        "Specified folder not found." => (
            "Le dossier spécifié est introuvable.",
            "Указанная папка не найдена.",
            "未找到指定的文件夹。",
        ),
        "Folder opened in Windows Explorer." => (
            "Dossier ouvert dans l’Explorateur Windows.",
            "Папка открыта в Проводнике Windows.",
            "已在 Windows 资源管理器中打开文件夹。",
        ),
        "Failed to open folder." => (
            "Impossible d’ouvrir le dossier.",
            "Не удалось открыть папку.",
            "打开文件夹失败。",
        ),
        "No files left to clean in the selected items (already clean)." => (
            "Aucun fichier restant à nettoyer dans la sélection (déjà propre).",
            "В выбранных категориях больше нет файлов для очистки (уже чисто).",
            "所选项目中已无可清理文件（已干净）。",
        ),
        "No active cleanup backup." => (
            "Aucune sauvegarde de nettoyage active.",
            "Нет активной резервной копии очистки.",
            "没有活动的清理备份。",
        ),
        "Preventive RAM & Cache Refresh" => (
            "Actualisation préventive RAM et cache",
            "Профилактическое обновление ОЗУ и кэша",
            "预防性内存与缓存刷新",
        ),
        "💾 Manual System Snapshot" => (
            "💾 Instantané système manuel",
            "💾 Ручной снимок системы",
            "💾 手动系统快照",
        ),
        "User-created safe restore point" => (
            "Point de restauration sûr créé par l’utilisateur",
            "Безопасная точка восстановления, созданная пользователем",
            "用户创建的安全还原点",
        ),
        "No snapshot found." => ("Aucun instantané trouvé.", "Снимок не найден.", "未找到快照。"),
        "All automatic tweaks already optimal!" => (
            "Tous les réglages automatiques sont déjà optimaux !",
            "Все автоматические настройки уже оптимальны!",
            "所有自动优化项均已处于最佳状态！",
        ),
        "Settings applied." => ("Paramètres appliqués.", "Настройки применены.", "设置已应用。"),
        "Elevated read-only 'sfc /verifyonly' console launched." => (
            "Console administrateur « sfc /verifyonly » en lecture seule lancée.",
            "Запущена консоль администратора «sfc /verifyonly» (только чтение).",
            "已启动管理员只读“sfc /verifyonly”检查控制台。",
        ),
        "Could not launch SFC verification (UAC prompt may have been declined)." => (
            "Impossible de lancer la vérification SFC (invite UAC peut-être refusée).",
            "Не удалось запустить проверку SFC (возможно, запрос UAC был отклонён).",
            "无法启动 SFC 验证（UAC 提示可能已被拒绝）。",
        ),
        "Live Guard Test Alert" => (
            "Alerte test de surveillance en direct",
            "Тестовое уведомление защиты",
            "实时守护测试警报",
        ),
        "Bottom-right live alert system is active! You will be notified instantly on lag spikes, thermal surges, or voltage/power drops." => (
            "Le système d’alerte en bas à droite est actif ! Vous serez averti instantanément en cas de pic de charge, surchauffe ou chute de puissance.",
            "Система уведомлений справа внизу активна! Вы мгновенно узнаете о скачках нагрузки, перегреве или просадках питания.",
            "右下角实时警报系统已激活！遇到负载飙升、温度骤升或电源异常时将立即提醒您。",
        ),
        "Report content is empty." => (
            "Le contenu du rapport est vide.",
            "Содержимое отчёта пусто.",
            "报告内容为空。",
        ),

        // ---- win_helpers.rs + DNS_PROVIDERS ----
        "Custom Plan" => ("Plan personnalisé", "Пользовательский план", "自定义电源计划"),
        "Power plans are only supported on Windows." => (
            "Les modes d’alimentation ne sont pris en charge que sur Windows.",
            "Схемы питания поддерживаются только в Windows.",
            "仅在 Windows 上支持电源计划。",
        ),
        "Invalid power plan GUID." => (
            "GUID du plan d’alimentation invalide.",
            "Недопустимый GUID схемы питания.",
            "无效的电源计划 GUID。",
        ),
        "Registry is only supported on Windows." => (
            "Le registre n’est pris en charge que sur Windows.",
            "Реестр поддерживается только в Windows.",
            "仅在 Windows 上支持注册表操作。",
        ),
        "Automatic (DHCP / ISP)" => (
            "Automatique (DHCP / FAI)",
            "Автоматически (DHCP / Провайдер)",
            "自动 (DHCP / 运营商)",
        ),
        "Custom / ISP DNS" => (
            "DNS personnalisé / FAI",
            "Пользовательский / DNS провайдера",
            "自定义 / 运营商 DNS",
        ),
        "DNS detection is only supported on Windows." => (
            "La détection DNS n’est prise en charge que sur Windows.",
            "Определение DNS поддерживается только в Windows.",
            "仅在 Windows 上支持 DNS 检测。",
        ),
        "Could not detect active network adapter." => (
            "Impossible de détecter la carte réseau active.",
            "Не удалось определить активный сетевой адаптер.",
            "无法检测到活动的网络适配器。",
        ),
        "No active internet network adapter found." => (
            "Aucune carte réseau connectée à Internet trouvée.",
            "Активный сетевой адаптер с доступом в интернет не найден.",
            "未找到已连接互联网的活动网卡。",
        ),
        "🏆 Fastest #1" => ("🏆 Plus rapide #1", "🏆 Самый быстрый #1", "🏆 最快 #1"),
        "🥈 #2 Fastest" => ("🥈 2e plus rapide", "🥈 2-й по скорости", "🥈 第 2 快"),
        "DNS configuration is only supported on Windows." => (
            "La configuration DNS est uniquement prise en charge sur Windows.",
            "Настройка DNS поддерживается только в Windows.",
            "仅在 Windows 上支持 DNS 配置。",
        ),
        "No valid IPv4 DNS addresses provided." => (
            "Aucune adresse DNS IPv4 valide fournie.",
            "Не указаны допустимые IPv4-адреса DNS.",
            "未提供有效的 IPv4 DNS 地址。",
        ),
        "Administrator (UAC) approval was cancelled for DNS change." => (
            "L’autorisation administrateur (UAC) pour le changement DNS a été annulée.",
            "Запрос прав администратора (UAC) для смены DNS отменён.",
            "已取消更改 DNS 的管理员 (UAC) 授权。",
        ),
        "Could not verify DNS change — UAC prompt may have been declined or adapter changed." => (
            "Impossible de vérifier le changement DNS — l’invite UAC a peut-être été refusée ou la carte a changé.",
            "Не удалось подтвердить смену DNS — запрос UAC мог быть отклонён или адаптер изменился.",
            "无法验证 DNS 更改 — UAC 提示可能已被拒绝或网卡已变更。",
        ),
        "Ultra-Fast Global Network & Privacy" => (
            "Réseau mondial ultra-rapide et confidentialité",
            "Сверхбыстрая глобальная сеть и приватность",
            "超快全球网络与隐私保护",
        ),
        "High Reliability & Global Anycast" => (
            "Haute fiabilité et Anycast mondial",
            "Высокая надёжность и глобальный Anycast",
            "高可靠性与全球任播",
        ),
        "Malware & Threat Blocking Security" => (
            "Blocage des logiciels malveillants et menaces",
            "Защита от вредоносных сайтов и угроз",
            "恶意软件与安全威胁拦截",
        ),
        "Ad & Tracker Blocking DNS" => (
            "DNS bloqueur de publicités et pisteurs",
            "DNS с блокировкой рекламы и трекеров",
            "广告与追踪器拦截 DNS",
        ),
        "Phishing & Safe Browsing Protection" => (
            "Protection anti-hameçonnage et navigation sûre",
            "Защита от фишинга и безопасный веб-сёрфинг",
            "防钓鱼与安全浏览保护",
        ),
        "Network" => ("Réseau", "Сеть", "网络"),
        _ => return None,
    };
    match lang {
        "fr" => Some(fr),
        "ru" => Some(ru),
        "zh" => Some(zh),
        _ => None,
    }
}
