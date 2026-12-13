# Port to Rust — Phases (port2rust.md)

План портирования elyprismlauncher (форк Prism Launcher, C++/Qt) на Rust.
Каждый крейт в `rust/` — порт конкретных C++ файлов; Qt I/O выведен за seam'ы
(трейты `Env`/`Fs`/`Hooks`), чистая логика тестируется без Qt.

- Источник: 833 файла C++ (~121k строк, без `libraries/`)
- Прогресс: ~78 файлов (~9%), 50 крейтов, 266 тестов (0 failures)
- Прогон: `scripts/run_port_tests.sh` (WSL Debian, все крейты)

---

## Правила портирования

1. Каждый крейт зеркалит исходный файл в module docs.
2. Каждый порт несёт тесты; C++-верное поведение важнее «красивого» Rust.
3. Qt I/O — за трейтами; seam'ы названы по заменяемым C++ точкам входа.
4. Крейты standalone (без workspace) — можно подключать в CMake по одному
   (фаза 4: через Corrosion).
5. Квирки сохраняются дословно — не «чинить» их (список ниже).

---

## Фаза 1 — чистая логика (без Qt) ✅ ЗАВЕРШЕНА

Файлы без прямого использования Qt. Мелкие; ценность — в средних утилитах.

Готово:
- `MMCTime` → `rust/time`
- `Net/Mode` → `rust/net`
- `MMCIcon` → `rust/mmcicon`
- `NewsDialog` (логика) → `rust/newsdialog`
- `InstanceCreationTask` (флоу) → `rust/instancecreation`
- `IconLabel` → `rust/iconlabel`
- `AssetsUtils` → `rust/assetsutils`
- `TexturePackPage` → `rust/texturepackpage`
- `PageContainer` → `rust/pagecontainer`
- `JavaChecker` (интерпретация) → `rust/javachecker`
- `Version` → `rust/version`
- `Commandline` → `rust/commandline`
- `ExponentialSeries` → `rust/exponentialseries`
- `InstanceCopyPrefs` → `rust/instancecopyprefs`
- `StringUtils::naturalCompare` → `rust/stringutils`
- `JavaInstall` (порядок) → `rust/javainstall`
- `AssertHelpers` → `rust/asserthelpers`
- `Filter` (комбинаторы) → `rust/filters`
- `PostLaunchCommand` (стейт-машина) → `rust/postlaunchcommand`
- `ParseUtils` (S3-время) → `rust/parseutils`
- `BaseInstaller` → `rust/baseinstaller`
- `InstanceName` → `rust/instancename`
- `GradleSpecifier` → `rust/gradlespecifier`

## Фаза 2 — QtCore-смежная логика со seam'ами ✅ ЗАВЕРШЕНА

JSON (`Json.h/cpp`), `FileSystem`, settings/INI, модели modplatform API,
meta/-энтити и JSON-форматы, парсеры версий minecraft/.

Готово (крейт ← файлы):
- `rust/json` ← `Json.h/cpp` — serde_json + Qt-семантика доступа
  (`get_str`/`get_bool`/`get_value`/`require_*` с `__placeholder__`)
- `rust/filesystem` ← `FileSystem.cpp` — atomic write, PathCombine/cleanPath,
  delete/move, path_depth/truncate
- `rust/inifile` ← `INIFile.cpp` — unescape/unquote/parseOldFileFormat
  (вкл. first-# truncation quirk)
- `rust/metaformat` ← `meta/JsonFormat.cpp` — MetadataVersion, Require-сеты,
  parse_index/version_list/version, `parse_iso_epoch`
- `rust/modindex` ← `ModIndex.cpp` + ResourceType — полная модель
  ModPlatform (`ModLoaderType::None = 0` как в C++)
- `rust/modrinth` ← `ModrinthPackIndex.cpp` + `mapMCVersionFromModrinth`
- `rust/flame` ← `FlameModIndex.cpp` + `PackManifest.cpp` (Flame::File/Manifest)
- `rust/atlauncher` ← `ATLPackManifest.cpp` + `ATLShareCode.cpp` +
  `ATLPackIndex.cpp`
- `rust/flameresolver` ← `flame/FileResolvingTask.cpp` (логика решений) +
  `ModPlatform::ResourceType`
- `rust/componentupdate` ← `ComponentUpdateTask.cpp` (ядро резолвера, 817 строк)
- `rust/mojangformat` ← `MojangVersionFormat.cpp`
- `rust/onesixformat` ← `OneSixVersionFormat.cpp`
- `rust/library` ← `Library.cpp` (RuntimeContext + runtime-логика)
- `rust/metamodel` ← `meta/Version.cpp` + `VersionList.cpp` + `Index.cpp`
  (merge/sort-ядро)
- `rust/settings` ← `Setting.cpp` + `SettingsObject.cpp` +
  `INISettingsObject.cpp` + `OverrideSetting.cpp` + `PassthroughSetting.cpp`
- `rust/hashutils` ← `HashUtils.cpp` (+ MD4, CF murmur2)
- `rust/exporttomodlist` ← `ExportToModList.cpp`
- `rust/modrinthapi` ← `ModrinthAPI.cpp` (URL/тела/категории)
- `rust/flameapi` ← `FlameAPI.cpp` (+ URL-билдеры из FlameAPI.h)
- `rust/resourceapi` ← `ResourceAPI.cpp` (эвристики сбора версий)
- `rust/ftbmanifest` ← `FTBPackManifest.cpp`
- `rust/technicprocessor` ← `TechnicPackProcessor.cpp`
- `rust/soldermanifest` ← `SolderPackManifest.cpp`
- `rust/overrideutils` ← `OverrideUtils.cpp`
- `rust/baseentity` ← `BaseEntity.cpp` (url()/isLoaded()/локальная стадия)
- `rust/ensuremetadata` ← `EnsureMetadataTask.cpp` (обработка ответов)

Итог фазы: полный прогон — 93 тест-бинаря, 266 passed, 0 failed.
Не портирован сознательно: NetJob/task-машина (остаётся в C++).

## Фаза 3 — UI: cxx-qt бриджи (в процессе; разблокирована)

`ui/` — ~40% файлов, QtWidgets. Стратегия: cxx-qt бриджи — Qt-виджеты
остаются в C++, логика уезжает в Rust (инкрементально).

Инструментарий РЕШЁН:
- cxx-qt 0.10.0 работает ТОЛЬКО с `cxx = "=1.0.176"` (lock workspace
  cxx-qt v0.10.0; crates.io cxx 1.0.206 отвергает `include!` в bridge
  foreign-блоках)
- референс синтаксиса: `examples/todo_app/src/todo_list.rs` из тега v0.10.0
  (книга на main описывает более новый синтаксис)
- Эталонный крейт: `rust/shaderpackmodel` ← `ShaderPackModel.h` — QObject
  `#[qobject] #[base = QAbstractListModel] #[qproperty(...)]`,
  `#[qinvokable]`, `cargo build` проходит (C++-генерация + Qt6 link)

Портировано:
- `rust/shaderpackmodel` ← `ui/pages/modplatform/ShaderPackModel.h`
- `rust/authsteps` ← `launcher/minecraft/auth/steps/*` (12 файлов, cxx-qt QObject)
- `rust/launcher_core` — cxx-qt модули для Qt-зависимых классов (см. ниже)

Дальше по приоритету: модели без виджетов (можно без cxx-qt), затем
страницы/диалоги.

## Фаза 4 — Интеграция и Corrosion (не начата)

Подключение Rust-крейтов в CMake-сборку через Corrosion:
- Настройка Corrosion в корневом CMakeLists.txt
- Генерация C++ заголовков из cxx-qt бриджей (cxx-qt-build)
- Линковка Rust крейтов как библиотек в CMake targets
- Замена C++ классов на Rust-реализации за seam'ами (NetworkProvider, Fs, Env)
- Построение dependency graph: rust/* → CMake targets
- CI: cargo build + cmake build в одном пайплайне

Ключевые цели:
1. `ely_shaderpackmodel` → CMake target `ely_shaderpackmodel`
2. `ely_authsteps` → CMake target `ely_authsteps`
3. `ely_launcher_core` → CMake target `ely_launcher_core`
4. Существующие крейты (`ely_json`, `ely_filesystem`, `ely_version`, `ely_time`, etc.)

## Фаза 5 — Полная замена и очистка (не начата)

Постепенная замена оставшихся C++ файлов на Rust-имплементации:
- Удаление портированных .cpp/.h файлов из CMake
- Переключение C++ кода на вызовы через cxx-qt/Corrosion бриджи
- Миграция NetJob/task-машины на Rust (async/tokio)
- Полный прогон тестов: 266+ unit + integration tests

---

## Сохранённые квирки (не «чинить»)

- `Version`: числовые секции сравниваются по длине (незначащие нули
  срезаются при парсинге); PreRelease сортируется НИЖЕ релиза; `+`-appendix
  игнорируется.
- `splitArgs`: одиночный `\` внутри кавычек съедается как escape.
- `timeToS3Time`: секунды смещения вминаются в минуты без округления.
- `MMCIcon::remove`: слот с theme `key` остаётся «present» после удаления.
- `JavaChecker`: строки stdout с `/bedrock/strata` пропускаются (GH-4125).
- `INIFile`: обрезка по первому `#` (parseOldFileFormat).
- `ATL`: «depandency» (опечатка API) читается как алиас.
- ComponentUpdate: `linked`-проход перетирает `Remove`-действия;
  захардкоженные версии (org.lwjgl→2.9.1, org.lwjgl3→3.1.2,
  intermediary→net.minecraft version) сохранены дословно.
- `onesixformat`: `mods` пишется из jarMods-списка; `MMC-absulute_url`
  (опечатка) читается только.
- `metamodel`: `setVersions` сортирует по rawTime DESC; recommended = первый
  `release`; `getBetterVersion` всегда отдаёт `release` вместо более нового
  snapshot.
- `settings`: `registerOverride` запрещает дубли ID — обёрнутая настройка
  живёт в чужом (глобальном) объекте; `QString::toBool`-семантика для строк.
- `hashutils`: векторы MD4 в печатном тексте RFC 1320 содержат опечатки
  (проверено против OpenSSL legacy MD4); CF murmur2 фильтрует
  tab/LF/CR/space, seed 1.
- `exporttomodlist`: CSV — один автор без кавычек, несколько — через `,` в
  кавычках; шаблон раскрывается последовательными replace (подставленный
  `{url}` внутри `{name}` тоже раскрывается); в `toPlainTXT` у FileName нет
  проверки на пустоту (пустые скобки честные).
- `flameapi`: noLoader-фолбэк в `getLatestVersion` побеждает только если
  новее И в map ровно 2 записи.
- `resourceapi`: ошибка парсинга в `getProjectVersions` возвращает
  частичный список НЕОТСОРТИРОВАННЫМ.
- `overrideutils`: путь режется по ПОСЛЕДНЕМУ вхождению имени с отбросом
  разделителя; `readOverrides` всегда дописывает пустую запись в конце и не
  останавливается на пустых строках в середине.
- `ensuremetadata`: `.disabled` срезается (9 символов) от имени РЕСУРСА;
  `updateMetadata` мутирует версию в `m_tempVersions` на месте; после
  ошибки парсинга записи Flame `updateMetadata` всё равно вызывается;
  пустой fingerprint-match обрывает весь проход.
- `metamodel`/`ensuremetadata`: JSON-доступ через Qt-семантику
  (`Map["missing"]` не паникует) — `ely_json::get_*`/`require_*`.
