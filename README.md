# GEEZA

Единый десктопный клиент для Windows на **Tauri / React / Rust**, объединяющий управление **VPN (sing-box)** и **обходом DPI (zapret)** в одном компактном интерфейсе.

> Текущая версия: `0.2.2-alpha`

## Возможности

- **Два режима работы с защитой от конфликтов** — переключение между `VPN` (TUN или системный прокси) и `Zapret` с автоматической остановкой конкурирующей службы и выгрузкой драйвера `WinDivert`.
- **Управление Zapret** — выбор стратегий `general*.bat`, автоподбор стратегии (Standard / DPI), настройка Game Filter, YouTube WS, IPSet и пользовательских списков.
- **Управление VPN (`sing-box`)** — импорт подписок и ссылок (`VLESS`, `VMess`, `Trojan`, `Hysteria2`, `Shadowsocks`), проверка пинга, интерактивная маршрутизация по категориям (`SagerNet` + `legiz-ru` + `MetaCubeX`), WFP Kill Switch, счётчик трафика.
- **Telegram WS-прокси (`tg-ws-proxy-rs`)** — внешний `tg-ws-proxy.exe` из официальных релизов с проверкой и автообновлением версии. Настройки (порт, секрет, `--host`/`--link-ip`, Cloudflare-домены и Worker, `--default-domains`, SOCKS5, размер пула WS, порядок апстримов и произвольные CLI-флаги) редактируются в настройках GEEZA и применяются перезапуском прокси; ссылка `tg://proxy` берётся из `--print-links`.
- **Темы оформления** — поддержка тёмной, светлой и системной темы Windows (по умолчанию выбирается системная тема с реакцией на её смену).
- **Автообновление** — проверка новых релизов (включая `-alpha`/`-beta` prerelease) на GitHub с загрузкой, прогресс-баром, тихой установкой и автоматическим перезапуском.
- **Один экземпляр приложения** — повторный запуск не плодит копии окна, а фокусирует уже открытый экземпляр.
- **Безопасное хранение конфигурации** — локальный `config.json` шифруется через Windows DPAPI.
- **Локализация** — русский и английский языки (все строки интерфейса вынесены в `src/locales/ru.ts` и `src/locales/en.ts`).

## Разработка и сборка

Требования: **Node.js**, **Rust / Cargo**, **Windows** (для работы со службами `zapret`, `WinDivert` и DPAPI).

```bash
# Установка зависимостей фронтенда
npm install

# Запуск в режиме разработки
npm run tauri dev
# или через скрипт:
dev.bat

# Сборка NSIS-установщика (или автоматически через GitHub Actions при пуше тега v*)
npm run tauri build
```

## Благодарности и сторонние компоненты (Third-Party & Acknowledgements)

GEEZA является независимым приложением-оболочкой (GUI) и **не аффилирован** с авторами перечисленных ниже проектов. Внешние движки и списки правил не встраиваются в исходный код GEEZA и загружаются напрямую из официальных репозиториев:

- **[sing-box](https://github.com/SagerNet/sing-box)** by SagerNet — лицензия [GPL-3.0](https://github.com/SagerNet/sing-box/blob/main/LICENSE). Используется как отдельный внешний процесс для VPN (TUN / системный прокси). Название `sing-box` принадлежит его авторам; GEEZA не является официальным клиентом sing-box.
- **[zapret-discord-youtube](https://github.com/Flowseal/zapret-discord-youtube)** by Flowseal — лицензия [MIT](https://github.com/Flowseal/zapret-discord-youtube/blob/main/LICENSE.txt). Стратегии, скрипты и сборка для Windows.
- **[zapret](https://github.com/bol-van/zapret)** by bol-van — лицензия [MIT](https://github.com/bol-van/zapret/blob/master/LICENSE.txt). Ядро обхода DPI (`winws2.exe`).
- **[tg-ws-proxy](https://github.com/Flowseal/tg-ws-proxy)** by Flowseal и **[tg-ws-proxy-rs](https://github.com/valnesfjord/tg-ws-proxy-rs)** by valnesfjord — лицензия MIT. Локальный MTProto-over-WebSocket прокси для Telegram подключается как отдельный внешний исполняемый файл: GEEZA загружает официальную Windows-сборку из релизов `valnesfjord/tg-ws-proxy-rs`, проверяет SHA256 и управляет ею через CLI, не встраивая код прокси в проект.
- **[WinDivert](https://github.com/basil00/WinDivert)** by basil00 — двойная лицензия [LGPL-3.0 / GPL-2.0](https://github.com/basil00/WinDivert/blob/master/LICENSE). Драйвер перехвата пакетов Windows, распространяется в составе сборки zapret.
- **[Cygwin (`cygwin1.dll`)](https://www.cygwin.com/)** — лицензия LGPL-3.0 (with linking exception). Поставляется в составе сборки zapret для Windows.
- **[sing-geosite](https://github.com/SagerNet/sing-geosite)** и **[sing-geoip](https://github.com/SagerNet/sing-geoip)** by SagerNet — лицензия GPL-3.0 / CC-BY-SA-4.0. Базовые наборы правил маршрутизации.
- **[sb-rule-sets](https://github.com/legiz-ru/sb-rule-sets)** by legiz-ru — наборы правил `.srs` для `sing-box` (РФ-сегмент, заблокированные сервисы, торрент-клиенты).
- **[meta-rules-dat](https://github.com/MetaCubeX/meta-rules-dat)** by MetaCubeX — GeoIP-правила для Telegram Desktop (`geoip-telegram.srs`).
- **[Medeo Font](https://github.com/DNFDEVS/medeo-font)** by DNF Studio — лицензия [SIL Open Font License 1.1](https://github.com/DNFDEVS/medeo-font/blob/main/LICENSE).
- **[Lucide Icons](https://lucide.dev/)** — лицензия ISC.
- **[Tauri](https://tauri.app/)**, **React**, **Tailwind CSS**, **Vite**, **Tokio**, **Reqwest**, **Serde** и другие open-source библиотеки (лицензии MIT / Apache-2.0).

## Отказ от ответственности (Disclaimer)

Программа предоставляется «как есть» (AS IS), без каких-либо гарантий. Пользователь самостоятельно несёт ответственность за соблюдение законов своей страны и условий использования сторонних сервисов.
