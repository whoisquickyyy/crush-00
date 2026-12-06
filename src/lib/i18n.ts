export type Lang = "ru" | "en";

export interface Dictionary {
  dropTitle: string;
  dropSub: string;
  tabAuto: string;
  tabVideo: string;
  tabImage: string;
  tabAudio: string;
  tabTgPack: string;
  autoRoutePrefix: string;
  autoRouteVideo: string;
  autoRouteImage: string;
  autoRouteAudio: string;
  presetDiscordTg: string;
  presetWebH264: string;
  presetLoop: string;
  presetExtract: string;
  limitLabel: string;
  formatLabel: string;
  codecLabel: string;
  presetWebp82: string;
  presetLossless: string;
  resizeLabel: string;
  resizeOrig: string;
  presetMp3: string;
  presetWav: string;
  presetTgSticker: string;
  presetTgVideo: string;
  presetTgEmoji: string;
  presetDiscordAsset: string;
  outline4px: string;
  trim3s: string;
  speedupFit: string;
  typeLabel: string;
  staticLimit: string;
  vp9Limit: string;
  targetLabel: string;
  emoji128: string;
  sticker320: string;
  autoCrushOnDrop: string;
  sameFolder: string;
  downloadsFolder: string;
  pressQueue: string;
  clearDone: string;
  noTargets: string;
  probing: string;
  dirBtn: string;
  crushedTelemetry: string;
  savedWord: string;
  executeCrush: string;
  crushingBtn: string;
  readyStatus: string;
  crushingStatus: string;
  doneStatus: string;
  errStatus: string;
  // Updater
  updBtn: string;
  updTitle: string;
  updCurrent: string;
  updRepoLabel: string;
  updCheckBtn: string;
  updChecking: string;
  updUpToDate: string;
  updAvailable: string;
  updDownloadBtn: string;
  updDownloading: string;
  updOpenRelease: string;
  updClose: string;
  updRepoPlaceholder: string;
  updNoRepo: string;
}

export const TRANSLATIONS: Record<Lang, Dictionary> = {
  ru: {
    dropTitle: "[ ПЕРЕТАЩИТЕ ФАЙЛЫ В ПРЕСС ]",
    dropSub: "MP4 • MOV • GIF • PNG • JPG • WAV • FLAC",
    tabAuto: "[ АВТО ]",
    tabVideo: "[ ВИДЕО ]",
    tabImage: "[ ФОТО ]",
    tabAudio: "[ АУДИО ]",
    tabTgPack: "[ TG ПАК ]",
    autoRoutePrefix: "АВТО-МАРШРУТ:",
    autoRouteVideo: "DISCORD/TG ≤10MB",
    autoRouteImage: "WEBP 82%",
    autoRouteAudio: "MP3 320K",
    presetDiscordTg: "DISCORD / TG",
    presetWebH264: "WEB H.264 (CRF 23)",
    presetLoop: "ЦИКЛ",
    presetExtract: "ИЗВЛЕЧЬ",
    limitLabel: "ЛИМИТ:",
    formatLabel: "ФОРМАТ:",
    codecLabel: "КОДЕК:",
    presetWebp82: "WEBP 82%",
    presetLossless: "БЕЗ ПОТЕРЬ (NO EXIF)",
    resizeLabel: "РЕСАЙЗ:",
    resizeOrig: "ОРИГ",
    presetMp3: "MP3 320K",
    presetWav: "ЧИСТЫЙ WAV (16B/44.1K)",
    presetTgSticker: "TG СТИКЕР (512PX)",
    presetTgVideo: "TG ВИДЕО (.WEBM)",
    presetTgEmoji: "TG ЭМОДЗИ (100x100)",
    presetDiscordAsset: "DISCORD ЭМОДЗИ / СТИКЕР",
    outline4px: "+ 4PX БЕЛАЯ ОБВОДКА",
    trim3s: "ОБРЕЗАТЬ 3С",
    speedupFit: "УСКОРИТЬ ДО 3С",
    typeLabel: "ТИП:",
    staticLimit: "СТАТИКА ≤256KB",
    vp9Limit: "VP9 ≤64KB",
    targetLabel: "ЦЕЛЬ:",
    emoji128: "ЭМОДЗИ 128PX",
    sticker320: "СТИКЕР 320PX",
    autoCrushOnDrop: "СЖАТЬ ПРИ СБРОСЕ",
    sameFolder: "В ТУ ЖЕ ПАПКУ (_crushed)",
    downloadsFolder: "ЗАГРУЗКИ/CRUSH_00",
    pressQueue: "ОЧЕРЕДЬ ПРЕССА",
    clearDone: "[ ОЧИСТИТЬ ]",
    noTargets: "НЕТ ФАЙЛОВ В ОЧЕРЕДИ",
    probing: "АНАЛИЗ...",
    dirBtn: "ПАПКА",
    crushedTelemetry: "СЖАТО:",
    savedWord: "СЭКОНОМЛЕНО",
    executeCrush: "ЗАПУСТИТЬ ПРЕСС",
    crushingBtn: "СЖАТИЕ...",
    readyStatus: "ГОТОВ",
    crushingStatus: "СЖАТИЕ",
    doneStatus: "ГОТОВО",
    errStatus: "ОШИБКА",
    updBtn: "ОБН",
    updTitle: "ОБНОВЛЕНИЕ ИЗ GIT / GITHUB",
    updCurrent: "ТЕКУЩАЯ ВЕРСИЯ:",
    updRepoLabel: "GITHUB РЕПОЗИТОРИЙ (OWNER/REPO):",
    updCheckBtn: "ПРОВЕРИТЬ",
    updChecking: "ПРОВЕРКА...",
    updUpToDate: "УСТАНОВЛЕНА ПОСЛЕДНЯЯ ВЕРСИЯ",
    updAvailable: "ДОСТУПНО ОБНОВЛЕНИЕ:",
    updDownloadBtn: "СКАЧАТЬ И ОБНОВИТЬ",
    updDownloading: "ЗАГРУЗКА...",
    updOpenRelease: "ОТКРЫТЬ РЕЛИЗ",
    updClose: "ЗАКРЫТЬ",
    updRepoPlaceholder: "owner/crush-00",
    updNoRepo: "Укажите owner/repo или URL GitHub-репозитория",
  },
  en: {
    dropTitle: "[ DROP TARGETS INTO PRESS ]",
    dropSub: "MP4 • MOV • GIF • PNG • JPG • WAV • FLAC",
    tabAuto: "[ AUTO ]",
    tabVideo: "[ VIDEO ]",
    tabImage: "[ IMAGE ]",
    tabAudio: "[ AUDIO ]",
    tabTgPack: "[ TG PACK ]",
    autoRoutePrefix: "AUTO-ROUTE:",
    autoRouteVideo: "DISCORD/TG ≤10MB",
    autoRouteImage: "WEBP 82%",
    autoRouteAudio: "MP3 320K",
    presetDiscordTg: "DISCORD / TG",
    presetWebH264: "WEB H.264 (CRF 23)",
    presetLoop: "LOOP",
    presetExtract: "EXTRACT",
    limitLabel: "LIMIT:",
    formatLabel: "FORMAT:",
    codecLabel: "CODEC:",
    presetWebp82: "WEBP 82%",
    presetLossless: "LOSSLESS CRUSH",
    resizeLabel: "RESIZE:",
    resizeOrig: "ORIG",
    presetMp3: "MP3 320K",
    presetWav: "CLEAN WAV (16B/44.1K)",
    presetTgSticker: "TG STICKER (512PX)",
    presetTgVideo: "TG VIDEO (.WEBM)",
    presetTgEmoji: "TG EMOJI (100x100)",
    presetDiscordAsset: "DISCORD EMOJI / STICKER",
    outline4px: "+ 4PX WHITE OUTLINE",
    trim3s: "TRIM 3S",
    speedupFit: "SPEEDUP FIT",
    typeLabel: "TYPE:",
    staticLimit: "STATIC ≤256KB",
    vp9Limit: "VP9 ≤64KB",
    targetLabel: "TARGET:",
    emoji128: "EMOJI 128PX",
    sticker320: "STICKER 320PX",
    autoCrushOnDrop: "AUTO-CRUSH ON DROP",
    sameFolder: "SAME FOLDER (_crushed)",
    downloadsFolder: "DOWNLOADS/CRUSH_00",
    pressQueue: "PRESS QUEUE",
    clearDone: "[ CLEAR DONE ]",
    noTargets: "NO TARGETS LOADED",
    probing: "PROBING...",
    dirBtn: "DIR",
    crushedTelemetry: "CRUSHED:",
    savedWord: "SAVED",
    executeCrush: "EXECUTE CRUSH",
    crushingBtn: "CRUSHING...",
    readyStatus: "READY",
    crushingStatus: "CRUSHING",
    doneStatus: "DONE",
    errStatus: "ERR",
    updBtn: "UPD",
    updTitle: "GIT / GITHUB UPDATES",
    updCurrent: "CURRENT VERSION:",
    updRepoLabel: "GITHUB REPOSITORY (OWNER/REPO):",
    updCheckBtn: "CHECK UPDATES",
    updChecking: "CHECKING...",
    updUpToDate: "UP TO DATE",
    updAvailable: "UPDATE AVAILABLE:",
    updDownloadBtn: "DOWNLOAD & INSTALL",
    updDownloading: "DOWNLOADING...",
    updOpenRelease: "OPEN RELEASE",
    updClose: "CLOSE",
    updRepoPlaceholder: "owner/crush-00",
    updNoRepo: "Enter GitHub owner/repo or repository URL",
  },
};
