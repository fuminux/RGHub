# RGHub
all you can see in this repo is vibecoded

**Лёгкая настройка мышей Logitech G напрямую по HID++ 2.0 — без G HUB, Logi Options+, драйверов и телеметрии.**

![Windows x64](https://img.shields.io/badge/Windows-x64-0078D4?style=flat-square&logo=windows&logoColor=white)
![Rust 2021](https://img.shields.io/badge/Rust-2021-DEA584?style=flat-square&logo=rust&logoColor=white)
![Версия 0.1.0](https://img.shields.io/badge/version-0.1.0-6f42c1?style=flat-square)
![Размер ~1,7 МБ](https://img.shields.io/badge/size-~1.7%20MB-2ea44f?style=flat-square)
![Лицензия MIT](https://img.shields.io/badge/license-MIT-blue?style=flat-square)

RGHub — два небольших нативных exe для Windows x64 и собственный установщик: консольный `rghub.exe` (~360 КБ), графический `rghub-ui.exe` (~1,3 МБ) и `rghub-setup.exe` (~2,3 МБ). Ядро — `std` и Win32 FFI, интерфейс и шрифты вшиты в exe. Никаких фоновых служб, аккаунтов и сети.

<p align="center">
  <img src="docs/screenshots/dpi.png" alt="RGHub — DPI, ступени и игровые пресеты" width="880">
</p>
<p align="center"><sub>Вкладка DPI: ступени и снайперский режим, автосохранение в профиль и игровые пресеты</sub></p>

## Возможности

- **Подсветка** — зоны мыши, режимы «Выкл / Статика / Дыхание / Цикл / Волна», выбор цвета, периода, интенсивности и направления волны.
- **DPI** — до 5 ступеней с ролями «По умолчанию» и «Снайпер (DPI-shift)», переключение кнопками мыши, быстрые пресеты и ручной ввод с проверкой.
- **Игровые пресеты** — автопереключение DPI, частоты опроса и ступеней при фокусе окна игры; каталог проверенных игр и добавление любого процесса.
- **Кнопки** — переназначение кнопок мыши на клавиши с модификаторами, медиа-клавиши, DPI и спецдействия; захват клавиши и сброс к заводскому действию.
- **Отклик, профиль, яркость** — частота опроса, режим onboard/host и яркость, если мышь их поддерживает.
- **Интерфейс** — фиксированное окно 1140×760 со своей рамкой, живой WebGL-фон, настраиваемое стекло, трей, автозагрузка, один экземпляр.

## Установка

1. Скачайте `rghub-setup.exe` из [Releases](../../releases/latest).
2. Запустите: права администратора не нужны, установка идёт для текущего пользователя в `%LOCALAPPDATA%\Programs\RGHub`.
3. Установщик создаёт ярлыки в меню «Пуск» и на рабочем столе, добавляет запись в «Установка и удаление программ» и предлагает запустить RGHub.

Удаление — «Параметры → Приложения → RGHub» или `uninstall.exe` в папке установки. Настройки при обычном удалении сохраняются; стереть их можно ключом `/PURGE`.

```powershell
.\rghub-setup.exe /S /NODESKTOP                        # тихая установка
.\rghub-setup.exe /S /D=D:\Apps\RGHub /AUTOSTART /RUN  # своя папка, автозагрузка, запуск
```

**Portable:** `rghub-portable-windows-x64.zip` из [Releases](../../releases/latest) — распакуйте в любое место и запустите `rghub-ui.exe`.

**Требования:** Windows 10/11 x64 и Microsoft Edge WebView2 Runtime для GUI (в Windows 11 обычно уже установлен). Без WebView2 работает только `rghub.exe`.

## Скриншоты

<p align="center"><sub>Скриншоты интерфейса с демонстрационными данными.</sub></p>

<table>
<tr>
<td width="50%"><img src="docs/screenshots/home.png" alt="RGHub — список устройств"><br><sub><b>Устройства</b> — найденные мыши и краткий статус</sub></td>
<td width="50%"><img src="docs/screenshots/lighting.png" alt="RGHub — подсветка"><br><sub><b>Подсветка</b> — режимы, цвета и период по зонам</sub></td>
</tr>
<tr>
<td width="50%"><img src="docs/screenshots/buttons.png" alt="RGHub — переназначение кнопок"><br><sub><b>Кнопки</b> — переназначение и сброс к заводским действиям</sub></td>
<td width="50%"><img src="docs/screenshots/button-editor.png" alt="RGHub — редактор кнопки"><br><sub><b>Редактор кнопки</b> — захват клавиши, модификаторы и быстрые пресеты</sub></td>
</tr>
<tr>
<td width="50%"><img src="docs/screenshots/game-editor.png" alt="RGHub — редактор игрового пресета"><br><sub><b>Игровой пресет</b> — DPI, частота опроса и ступени для игры</sub></td>
<td width="50%"><img src="docs/screenshots/appearance.png" alt="RGHub — настройки фона"><br><sub><b>Оформление</b> — палитры, пресеты, движение и затемнение фона</sub></td>
</tr>
</table>

## Быстрый старт

```powershell
rghub list          # найти устройства
rghub info          # всё о первой мыши: DPI, частота, подсветка
rghub light --list  # зоны, эффекты и текущий эффект
rghub dpi 1600      # установить DPI 1600
rghub rate 500      # установить 500 Гц
```

Выбор устройства — `--dev N` (нумерация как в `rghub list`).

## Сборка

```powershell
cargo build --release --locked                                         # приложение
cargo build --release --locked --manifest-path installer\Cargo.toml   # установщик
pwsh .\scripts\package.ps1                                             # dist\: setup, zip, SHA256SUMS
```

Нужны Windows x64 и Rust stable. Локальный предпросмотр README в стиле GitHub: `python scripts\preview_readme.py`.

## Ограничения

- Не запускайте RGHub одновременно с G HUB, Logi Options+, OpenRGB, Solaar и другими HID++-клиентами — они конфликтуют за устройство.
- Макросы и скрипты не поддерживаются: RGHub не заменяет G HUB для макросов и сложных раскладок профилей.
- `0x8071`, `0x8061` и `0x8040` реализованы по спецификации и на G502 HERO не проверялись — у неё нет этих фич.
- `--persist` пишет в EEPROM — используйте осознанно. Без `--release` после `0x8071` прошивка не экономит батарею.
- Бинарники не подписаны Authenticode: SmartScreen может предупредить при первом запуске. Только Windows.

## Документация

- [docs/TECHNICAL.md](docs/TECHNICAL.md) — все команды и параметры CLI, протокол HID++ 2.0, проверка на железе, GUI и IPC, тихие ключи установщика, структура проекта.

## Лицензия

MIT. См. [LICENSE](LICENSE).
