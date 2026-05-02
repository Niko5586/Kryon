# Инструкция по запуску Hardware Scanner

## Что нужно скачать и установить

### 1. Rust (обязательно)
Ядро программы написано на Rust. Это самый важный компонент.

**Установка:**
- Перейдите на https://rustup.rs/
- Скачайте установщик для вашей ОС (Windows/Linux/macOS)
- Запустите установку

**Проверка установки:**
```bash
rustc --version
cargo --version
```

### 2. Для C++ примера (опционально)
- **Windows**: Visual Studio Build Tools или MinGW
- **Linux**: `sudo apt install build-essential` (Ubuntu/Debian) или `sudo dnf groupinstall "Development Tools"` (Fedora)

### 3. Для C# примера (опционально)
- **.NET SDK**: https://dotnet.microsoft.com/download
- Проверка: `dotnet --version`

### 4. Для Java/Kotlin примера (опционально)
- **JDK 11+**: https://adoptium.net/
- **JNA библиотека** (для подключения к Rust): скачайте с https://github.com/java-native-access/jna
- Проверка: `java --version`

---

## Пошаговый запуск

### Шаг 1: Сборка Rust библиотеки

Откройте терминал в папке проекта:

```bash
cd hardware-scanner
cargo build --release
```

После сборки вы найдете библиотеку в папке `target/release/`:
- **Windows**: `hardware_scanner.dll`
- **Linux**: `libhardware_scanner.so`
- **macOS**: `libhardware_scanner.dylib`

### Шаг 2: Запуск примеров

#### Вариант A: Только Rust (самый простой)
```bash
cargo run --release
```
Вы увидите JSON с информацией о железе.

#### Вариант B: C++ пример

**Linux:**
```bash
g++ -o scanner_cpp cpp_example/main.cpp -L./target/release -lhardware_scanner -Wl,-rpath,./target/release
./scanner_cpp
```

**Windows (PowerShell с MSVC):**
```powershell
cl /I. cpp_example\main.cpp /link /LIBPATH:.\target\release hardware_scanner.lib
.\scanner_cpp.exe
```

#### Вариант C: C# пример

Создайте проект и добавьте файл Program.cs:
```bash
cd csharp_example
dotnet new console --force
# Замените Program.cs на наш файл
# Скопируйте libhardware_scanner.so в папку проекта
dotnet run
```

#### Вариант D: Java пример

1. Скачайте JNA jar файлы
2. Скомпилируйте:
```bash
javac -cp ".:jna.jar" HardwareScanner.java
```
3. Запустите (укажите путь к .so файлу):
```bash
java -Djava.library.path=../target/release -cp ".:jna.jar" HardwareScanner
```

---

## Структура проекта

```
hardware-scanner/
├── Cargo.toml              # Конфигурация Rust
├── src/
│   └── lib.rs              # Основной код сканера (Rust)
├── cpp_example/
│   └── main.cpp            # Пример на C++
├── csharp_example/
│   └── Program.cs          # Пример на C#
├── java_example/
│   └── HardwareScanner.java # Пример на Java
└── README.md               # Эта инструкция
```

## Что делает программа

Сканирует и возвращает в формате JSON:
- **ОС**: название, версия, ядро, архитектура
- **CPU**: количество ядер, производитель, модель, частота
- **Память**: общий объем, свободно, использовано
- **Диски**: имя, точка монтирования, файловая система, объем
- **Сеть**: имя интерфейса, MAC-адрес, трафик

## Troubleshooting

**Ошибка "library not found":**
- Убедитесь, что библиотека собрана (`cargo build --release`)
- Проверьте путь к библиотеке в коде примера
- На Linux может потребоваться `export LD_LIBRARY_PATH=./target/release`

**Ошибка компиляции Rust:**
- Обновите Rust: `rustup update`
- Проверьте версию: должна быть 1.70+

Нужна помощь с конкретным языком? Пишите!
