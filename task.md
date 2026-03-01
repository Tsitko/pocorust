# Учебная карта проекта

## Цель
Проект нужен не только для реализации аналога POCO на Rust, но и как практический способ понять природу Rust на трех уровнях:

- низкий уровень: компиляция, layout данных, память, владение, unsafe, ABI, concurrency;
- высокий уровень: проектирование API, модулей, инвариантов, безопасных абстракций;
- средний уровень: код как инструмент проверки идей, а не как самостоятельная цель.

## Главный принцип
Каждый этап должен отвечать не на вопрос "что мы написали", а на вопросы:

1. Что стало понятнее про низкий уровень Rust?
2. Что стало понятнее про архитектуру и дизайн API?
3. Какие ограничения Rust проявились на практике?
4. Какие идеи из C++/POCO стоит сохранить, а какие нужно переосмыслить?

## Рабочий цикл каждого этапа
1. Выбрать небольшой модуль или подсистему POCO.
2. До реализации выписать вопросы по Rust, которые должен прояснить этап.
3. Сделать минимально достаточную реализацию.
4. Провести тестирование.
5. Зафиксировать выводы не только про код, но и про язык, компиляцию, память и архитектуру.

## Таблица этапов

| Этап | Модуль POCO / тема | Что понять про Rust | Критерий завершения |
| --- | --- | --- | --- |
| 0 | База проекта | Cargo workspace, crates, `cfg`, feature flags, platform split, правила для `unsafe` | Есть структура workspace, описаны границы модулей, политика `unsafe`, тестов и платформ |
| 1 | Foundation: время, UUID, ошибки, utility types | Layout структур и enum, `String` vs `&str`, move/copy/clone, newtype, инварианты в типах | Есть базовые доменные типы и модель ошибок, понятны решения по ownership и representation |
| 2 | Filesystem и ресурсные обертки | RAII, `Drop`, владение дескрипторами, жизненный цикл ресурса, safe API над OS handles | Есть минимальные file/path abstractions, тесты на корректное управление ресурсами |
| 3 | Streams и I/O abstractions | Traits, `dyn Trait`, object safety, monomorphization, buffering, реальные копирования | Есть базовые stream abstractions и адаптация к `Read`/`Write`, зафиксированы trade-offs generic vs dynamic dispatch |
| 4 | Память и контейнеры | `Box`, `Rc`, `Arc`, `Cell`, `RefCell`, `Mutex`, aliasing, `MaybeUninit`, raw pointers, локализация `unsafe` | Есть хотя бы 1-2 учебные структуры данных или memory abstractions и явная фиксация инвариантов |
| 5 | Threads и synchronization | `Send`, `Sync`, atomics, memory ordering, thread lifetime, mutex semantics | Есть минимальный набор thread/sync abstractions или тонких оберток, понятна модель thread safety в Rust |
| 6 | Net: sockets, addresses, polling | FFI к системным API, `repr(C)`, ABI, ownership дескрипторов, nonblocking I/O, platform-specific code | Есть рабочие socket abstractions и документированы платформенные различия и unsafe-границы |
| 7 | Async-слой поверх I/O | `async fn`, state machines, pinning, polling model, allocation behavior в async, runtime-agnostic API | Есть минимальная async-интеграция и понимание, где async оправдан архитектурно |
| 8 | Config, parsing, serialization | Borrowed vs owned data, zero-copy parsing, lifetime-heavy API, ошибки парсинга | Есть конфигурационный слой или парсер, где явно отражена модель владения |
| 9 | Factories, type erasure, extensibility | `Any`, downcasting, trait objects, отсутствие классической reflection, `'static`-ограничения | Есть хотя бы один extensibility-механизм, показывающий, как Rust заменяет C++ patterns |
| 10 | FFI с C/C++ | `repr(C)`, ABI contracts, panic boundaries, освобождение памяти, nullable pointers, error conventions | Есть небольшой FFI boundary и safe wrapper поверх него |
| 11 | Capstone: небольшой C++ проект поверх нашей библиотеки | Проверка естественности API, объема `unsafe`, соответствия Rust-модели вместо прямого переноса C++ | Реализован небольшой внешний проект, есть postmortem по архитектуре и ограничениям |

## Приоритет этапов
Рекомендуемый порядок:

1. База проекта
2. Foundation
3. Filesystem и ресурсы
4. Streams и I/O abstractions
5. Threads и synchronization
6. Net
7. Async
8. Память и контейнеры
9. Config/parsing
10. Factories/extensibility
11. FFI
12. Capstone

Этот порядок выбран так, чтобы сначала пройти базовые механизмы владения, ресурсов, I/O и concurrency, а уже потом идти в более сложные и архитектурно спорные зоны.

## Что фиксировать после каждого этапа
После каждого этапа нужно добавить короткий postmortem:

1. Три low-level вывода.
2. Три architectural вывода.
3. Что в C++ хотелось бы сделать привычным способом, но в Rust лучше иначе.
4. Какие инварианты удалось выразить типами.
5. Где `unsafe` был действительно неизбежен и почему.

## Как оценивать полезность этапа
Этап считается успешным, если он дал хотя бы одно из следующего:

- прояснил, как компилятор или модель памяти Rust влияет на дизайн;
- заставил явно определить ownership-модель;
- показал границу между safe и unsafe;
- выявил, какие абстракции из POCO естественны для Rust, а какие нет.

Если этап дал только код без новых выводов о языке и архитектуре, значит он был проведен плохо.

## Этап 0: стартовый backlog
На этапе 0 нужно сделать следующее:

1. Создать Cargo workspace.
2. Задать стартовые crate boundaries.
3. Зафиксировать направленность зависимостей между crates.
4. Ввести базовые правила для `unsafe`, warnings, feature flags и профилей сборки.
5. Подготовить площадку для этапа 1 без преждевременной реализации API.

### Предлагаемая структура workspace
- `crates/poco`: фасадный crate с re-export модулей.
- `crates/poco-foundation`: базовые типы, ошибки, время, UUID, utility layer.
- `crates/poco-filesystem`: файловая система и ресурсные обертки.
- `crates/poco-io`: streams и I/O abstractions.
- `crates/poco-sync`: threads и synchronization abstractions.
- `crates/poco-net`: сетевые абстракции, зависящие от foundation/io/sync.

### Инварианты этапа 0
- Зависимости должны идти только снизу вверх, без циклов.
- `poco-foundation` должен оставаться самым нижним слоем.
- OS-facing crates могут требовать `std`.
- `unsafe` пока не нужен; когда появится, он должен быть локализован и документирован.
- Stage 0 не должен пытаться реализовать содержимое этапов 1+.
