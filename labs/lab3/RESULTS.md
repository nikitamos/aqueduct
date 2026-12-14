# Результаты выполнения тест-кейсов

## 1. Окружение и сборка

| Параметр | Значение |
|----------|----------|
| Дата прогона | 14.12.2026 |
| Ветка / коммит | `labs` / `d82f2f4` + исправления D11–D17 |
| ОС | Arch Linux, Linux 6.x |
| Rust / Cargo | Rust 1.100.1, edition 2024 |
| Trunk | 0.22, `wasm32-unknown-unknown` |
| Браузеры | Chromium 159.0.8154.6, Firefox 159.0, WebKitGTK 2.54.4 |
| Python / Playwright | Python 3.14, Playwright 1.65 |
| Стенд | `caelus/dist`, статический HTTP-сервер |

Сборка:

```bash
cd caelus
trunk build --release
```

Сборка завершилась успешно, `caelus/dist/index.html` и WASM-модуль сформированы. Модульные и интеграционные тесты:

```bash
cargo test --workspace
cargo llvm-cov --workspace --fail-under-lines 70 --summary-only
```

Итог: **232 теста пройдено, 1 ignored, 0 failed**; покрытие строк — **86,87 %** (`TOTAL ... 86.87%` в отчёте `cargo llvm-cov`).

## 2. Первый прогон: исходная сборка `d82f2f4`

Первый прогон выполнялся на исходной сборке без исправлений, в Chromium, по 33 тест-кейсам. Результат: **25 из 33 пройдено (75,76 %)**, 8 падений.

| Тест-кейс | Причина падения | Дефект |
|-----------|-----------------|--------|
| TC-05 | 12 номеров строк вместо 11 | D12 |
| TC-06 | 4 номера вместо 3 | D12 |
| TC-19 | отрицательный размер принимается | D13 |
| TC-20 | `NaN` и `inf` принимаются | D13 |
| TC-25 | спецсимволы LaTeX не экранируются | D14 |
| TC-31 | документ выше окна при 1024×768 | D15 |
| TC-32 | стартовый предпросмотр пуст | D11 |
| TC-33 | пустая схема экспортируется в SVG | D17 |

Свидетельства: [JSON первого прогона](../lab4/evidence/regression-before/results-chromium.json), [скриншоты первого прогона](../lab4/evidence/regression-before/screenshots/), [отсутствие favicon](../lab4/evidence/regression-before/screenshots/favicon-missing.png) (D16).

> Первый прогон запускался против сборки исходного коммита `d82f2f4`; тест-кейсы и окружение — финальные. Поэтому в каталоге `regression-before` сохранены именно падающие состояния, а не копия финальных скриншотов.

## 3. Финальный прогон

| Браузер | Всего тестов | Пройдено | Падений | Время | Отчёт |
|---------|-------------:|---------:|--------:|------:|-------|
| Chromium | 47 (33 TC + 14 ЛР4) | 47 | 0 | 30,69 с | [results-chromium.json](../lab4/evidence/results-chromium.json) |
| Firefox | 47 (33 TC + 14 ЛР4) | 47 | 0 | 42,87 с | [results-firefox.json](../lab4/evidence/results-firefox.json) |

Команды:

```bash
python3 labs/lab4/e2e/run.py --browser chromium
python3 labs/lab4/e2e/run.py --browser firefox
```

Каждый тест создаёт отдельный контекст браузера и сохраняет скриншот в `labs/lab4/evidence/screenshots/`. Для каждого тест-кейса скриншот имеет имя `TC-XX.png`; в состоянии падения сохраняется именно упавший экран (см. каталог `regression-before`).

## 4. Результаты по тест-кейсам

| TC | Приоритет | Требование | Chromium | Firefox | Скриншот |
|----|-----------|------------|----------|---------|----------|
| TC-01 | Высокий | FR-1, FR-4 | Пройден | Пройден | [TC-01.png](../lab4/evidence/screenshots/TC-01.png) |
| TC-02 | Средний | FR-4, FR-7 | Пройден | Пройден | [TC-02.png](../lab4/evidence/screenshots/TC-02.png) |
| TC-03 | Высокий | FR-1, FR-2 | Пройден | Пройден | [TC-03.png](../lab4/evidence/screenshots/TC-03.png) |
| TC-04 | Высокий | FR-2, NFR-4 | Пройден | Пройден | [TC-04.png](../lab4/evidence/screenshots/TC-04.png) |
| TC-05 | Средний | FR-5 | Пройден | Пройден | [TC-05.png](../lab4/evidence/screenshots/TC-05.png) |
| TC-06 | Средний | FR-5 | Пройден | Пройден | [TC-06.png](../lab4/evidence/screenshots/TC-06.png) |
| TC-07 | Высокий | FR-6 | Пройден | Пройден | [TC-07.png](../lab4/evidence/screenshots/TC-07.png) |
| TC-08 | Высокий | FR-7 | Пройден | Пройден | [TC-08.png](../lab4/evidence/screenshots/TC-08.png) |
| TC-09 | Высокий | FR-19 | Пройден | Пройден | [TC-09.png](../lab4/evidence/screenshots/TC-09.png) |
| TC-10 | Высокий | FR-3, FR-19 | Пройден | Пройден | [TC-10.png](../lab4/evidence/screenshots/TC-10.png) |
| TC-11 | Высокий | FR-9 | Пройден | Пройден | [TC-11.png](../lab4/evidence/screenshots/TC-11.png) |
| TC-12 | Высокий | FR-10 | Пройден | Пройден | [TC-12.png](../lab4/evidence/screenshots/TC-12.png) |
| TC-13 | Высокий | FR-4 | Пройден | Пройден | [TC-13.png](../lab4/evidence/screenshots/TC-13.png) |
| TC-14 | Высокий | FR-3 | Пройден | Пройден | [TC-14.png](../lab4/evidence/screenshots/TC-14.png) |
| TC-15 | Средний | FR-16 | Пройден | Пройден | [TC-15.png](../lab4/evidence/screenshots/TC-15.png) |
| TC-16 | Высокий | FR-8, FR-16 | Пройден | Пройден | [TC-16.png](../lab4/evidence/screenshots/TC-16.png) |
| TC-17 | Высокий | FR-8, FR-16 | Пройден | Пройден | [TC-17.png](../lab4/evidence/screenshots/TC-17.png) |
| TC-18 | Средний | FR-8 | Пройден | Пройден | [TC-18.png](../lab4/evidence/screenshots/TC-18.png) |
| TC-19 | Высокий | FR-8 | Пройден | Пройден | [TC-19.png](../lab4/evidence/screenshots/TC-19.png) |
| TC-20 | Высокий | FR-8 | Пройден | Пройден | [TC-20.png](../lab4/evidence/screenshots/TC-20.png) |
| TC-21 | Средний | FR-18 | Пройден | Пройден | [TC-21.png](../lab4/evidence/screenshots/TC-21.png) |
| TC-22 | Средний | FR-18 | Пройден | Пройден | [TC-22.png](../lab4/evidence/screenshots/TC-22.png) |
| TC-23 | Высокий | FR-13 | Пройден | Пройден | [TC-23.png](../lab4/evidence/screenshots/TC-23.png) |
| TC-24 | Высокий | FR-13, FR-16 | Пройден | Пройден | [TC-24.png](../lab4/evidence/screenshots/TC-24.png) |
| TC-25 | Средний | FR-13 | Пройден | Пройден | [TC-25.png](../lab4/evidence/screenshots/TC-25.png) |
| TC-26 | Высокий | FR-14 | Пройден | Пройден | [TC-26.png](../lab4/evidence/screenshots/TC-26.png) |
| TC-27 | Средний | FR-15 | Пройден | Пройден | [TC-27.png](../lab4/evidence/screenshots/TC-27.png) |
| TC-28 | Низкий | FR-15 | Пройден | Пройден | [TC-28.png](../lab4/evidence/screenshots/TC-28.png) |
| TC-29 | Низкий | FR-20 | Пройден | Пройден | [TC-29.png](../lab4/evidence/screenshots/TC-29.png) |
| TC-30 | Высокий | NFR-1 | Пройден | Пройден | [TC-30.png](../lab4/evidence/screenshots/TC-30.png) |
| TC-31 | Высокий | NFR-3 | Пройден | Пройден | [TC-31.png](../lab4/evidence/screenshots/TC-31.png) |
| TC-32 | Высокий | FR-4, FR-6 | Пройден | Пройден | [TC-32.png](../lab4/evidence/screenshots/TC-32.png) |
| TC-33 | Низкий | FR-7, FR-13, FR-14 | Пройден | Пройден | [TC-33.png](../lab4/evidence/screenshots/TC-33.png) |

Итог по тест-кейсам: **33/33 в Chromium и Firefox, 100 %**.

## 5. Измерения нефункциональных требований

Источник: [manifest.json](../lab4/evidence/graphics/manifest.json), сгенерирован скриптом `labs/lab4/e2e/generate_graphics.py` на финальной сборке.

| Проверка | Значение | Вывод |
|----------|----------|-------|
| NFR-1, 100 блоков | 26,9 мс | < 500 мс, бюджет выполнен |
| NFR-3, 1024×768 | `scrollWidth=1024`, `scrollHeight=768` при `clientWidth=1024`, `clientHeight=768` | переполнения нет |
| NFR-3, 1280×800 | `1280×800` при `1280×800` | переполнения нет |
| NFR-3, 1920×1080 | `1920×1080` при `1920×1080` | переполнения нет |
| Масштаб 125 % | ширина 1280, высота документа 1000 при окне 800 | горизонтального переполнения нет, вертикальная прокрутка доступна |
| Масштаб 150 % | ширина 1280, высота документа 1200 при окне 800 | горизонтального переполнения нет, контент доступен |
| Мобильная эмуляция 390×844 | `390×844`, редактор доступен | приложение работоспособно вне гарантированной NFR-3 ширины |
| Стартовое состояние | 8 блоков, 11 номеров строк | SAMPLE отрисован сразу |

Схема из 100 блоков масштабируется целиком в панель предпросмотра: отдельные подписи при таком количестве мелкие, но документ не переполняется и не требует горизонтальной прокрутки. Это ограничение читаемости, а не нарушение NFR-1; в отчёте ЛР4 оно отмечено как рекомендация.

## 6. Закрытие дефектов

| Дефект | Требования | Важность | Статус | Свидетельство |
|--------|------------|----------|--------|---------------|
| D11 | FR-4, FR-6, UR-2 | Высокая | Исправлено | [до](../lab4/evidence/regression-before/screenshots/TC-32.png) / [после](../lab4/evidence/screenshots/TC-32.png) |
| D12 | FR-5 | Средняя | Исправлено | [до](../lab4/evidence/regression-before/screenshots/TC-05.png) / [после](../lab4/evidence/screenshots/TC-05.png) |
| D13 | FR-8, FR-16 | Высокая | Исправлено | [до](../lab4/evidence/regression-before/screenshots/TC-19.png) / [после](../lab4/evidence/screenshots/TC-19.png) |
| D14 | FR-13, BR-3 | Средняя | Исправлено | [до](../lab4/evidence/regression-before/screenshots/TC-25.png) / [после](../lab4/evidence/screenshots/TC-25.png) |
| D15 | NFR-3, FR-4 | Высокая | Исправлено | [до](../lab4/evidence/regression-before/screenshots/TC-31.png) / [после](../lab4/evidence/screenshots/TC-31.png) |
| D16 | NFR-6, FR-4 | Низкая | Исправлено | [до](../lab4/evidence/regression-before/screenshots/favicon-missing.png) / [иконка](../lab4/evidence/graphics/favicon.svg) |
| D17 | FR-14, FR-7 | Низкая | Исправлено | [до](../lab4/evidence/regression-before/screenshots/TC-33.png) / [после](../lab4/evidence/screenshots/TC-33.png) |

Все дефекты, найденные в ЛР3, закрыты; повторный прогон подтверждает отсутствие регрессий. Подробные описания — в [DEFECTS.md](DEFECTS.md) и корневом [ISSUES.md](../../ISSUES.md).

## 7. Метрики

| Метрика | Формула | Первый прогон | Финал |
|---------|---------|---------------|-------|
| $T_{SP}$ | $T_{Success}/T_{Total}\cdot100\%$ | 25/33 = 75,76 % | 33/33 = 100 % |
| $T_E$ | $T_{Executed}/T_{Planned}\cdot100\%$ | 33/33 = 100 % | 33/33 = 100 % |
| $R_C$ | $R_{Covered}/R_{Total}\cdot100\%$ | 17/17 = 100 % | 17/17 = 100 % |
| $D_{high}^{FTP}$ | $D_{high}^{Closed}/D_{high}^{Found}\cdot100\%$ | — | 3/3 = 100 % |
| $D_{medium}^{FTP}$ | $D_{medium}^{Closed}/D_{medium}^{Found}\cdot100\%$ | — | 2/2 = 100 % |
| $D_{low}^{FTP}$ | $D_{low}^{Closed}/D_{low}^{Found}\cdot100\%$ | — | 2/2 = 100 % |
| $S$ | стоп-фактор | No ($T_{SP}\ge50\%$) | No |

## 8. Заключение

Тест-план выполнен полностью: 33 из 33 тест-кейсов пройдены в Chromium и Firefox, все 17 функциональных требований покрыты позитивными и негативными проверками, дефекты D11–D17 закрыты. Сборка готова к демонстрации; остаточные риски (сокращённый набор проверок WebKitGTK, зависимость палитры от CDN, мелкий масштаб схемы из 100 блоков) зафиксированы в отчёте ЛР4.
