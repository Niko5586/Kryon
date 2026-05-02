#include <iostream>
#include <string>

// Подключение к Rust библиотеке
// Для компиляции нужно указать путь к .so/.dll файлу
extern "C" {
    char* scan_hardware();
    void free_string(char* s);
}

int main() {
    std::cout << "=== Hardware Scanner (C++) ===" << std::endl;
    
    // Вызов функции из Rust
    char* result = scan_hardware();
    std::string json(result);
    
    std::cout << "Hardware Info (JSON): " << json << std::endl;
    
    // Освобождение памяти
    free_string(result);
    
    return 0;
}
