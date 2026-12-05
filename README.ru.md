<p align="center"><img src="docs/zrazefine-mark.svg" width="104" alt="ZRAZEFINE"></p>
<h1 align="center">ZRAZEFINE</h1>
<p align="center"><a href="README.md">English</a> · <b>Русский</b></p>
<p align="center">Minecraft на iPhone и iPad. Нативный клиент на Rust.</p>
<p align="center">
  <img alt="iOS 15+" src="https://img.shields.io/badge/iOS%20%2F%20iPadOS-15%2B-111111?style=flat-square">
  <img alt="Java Edition 26.3" src="https://img.shields.io/badge/Java%20Edition-26.3-111111?style=flat-square">
  <img alt="MIT" src="https://img.shields.io/badge/License-MIT-111111?style=flat-square">
</p>
<p align="center">
  <a href="https://github.com/zrazefine/Zrazefine-ios/actions/workflows/ios.yml"><strong>Скачать сборки</strong></a> ·
  <a href="https://t.me/onetoller">Telegram</a> ·
  <a href="https://youtube.com/@onezraze">YouTube</a>
</p>

---

## О проекте

ZRAZEFINE — независимый мобильный клиент с поддержкой iOS 15, нативной производительностью и минималистичным чёрно-белым интерфейсом.

- Minecraft: Java Edition 26.3, реализованный на Rust.
- Сенсорное управление, поддержка контроллеров и клавиатуры.
- Настраиваемое меню управления Z и обновлённый экран запуска.
- Одиночные миры, многопользовательская игра и поддерживаемые наборы ресурсов.

## Скачивание и установка

[Релизы](https://github.com/zrazefine/Zrazefine-ios/releases) · [Сайт проекта](https://zrazefine.github.io/Zrazefine-ios/ru.html)

Собственная версия клиента начинается с **1.0.0**, идентификатор приложения — `com.zrazefine.minecraft`. Перед переходом со старого идентификатора сохраните миры и настройки: iOS считает новую сборку отдельным приложением. Имя публикуемого файла — `ZRAZEFINE-iOS.ipa`.

1. Откройте [сборки iOS](https://github.com/zrazefine/Zrazefine-ios/actions/workflows/ios.yml).
2. Выберите успешную сборку и скачайте артефакт с неподписанным IPA.
3. Распакуйте ZIP и установите IPA совместимым способом.
4. Запустите приложение и выполните первоначальную настройку.

Минимальная целевая версия — iOS/iPadOS 15.0. Работоспособность предыдущей сборки подтверждена пользователем на iPad 9 с iPadOS 15.5; обновлённая сборка и другие устройства требуют отдельной проверки. Для установки неподписанного IPA нужен совместимый инструмент подписи или установки приложений.

## Разработка

GitHub Actions собирает клиент и сохраняет неподписанный IPA. Техническая документация доступна в [docs/ios.md](docs/ios.md) на английском языке. Сообщить о воспроизводимой ошибке можно в разделе [Issues](https://github.com/zrazefine/Zrazefine-ios/issues).

## Лицензия и авторы

Проект поддерживается **ZRAZEFINE**. Это независимая адаптация проектов [Horizon Pocket Edition](https://github.com/shopifygav222/horizon-pocket-edition-ios), [Starling](https://github.com/starling-client/starling) и [Horizon](https://github.com/ludovic111/horizon), распространяемых по лицензии MIT. Авторские права оригинальных разработчиков сохранены: [LICENSE](LICENSE) и [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md).

Не является официальным продуктом Minecraft и не связан с Mojang или Microsoft. Игровые файлы загружаются отдельно; для сетевой игры необходима соответствующая учётная запись и право на игру.
