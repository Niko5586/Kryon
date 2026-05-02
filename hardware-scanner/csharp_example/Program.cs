using System;
using System.Runtime.InteropServices;

class HardwareScanner
{
    // Подключение к Rust библиотеке
    [DllImport("libhardware_scanner.so", CallingConvention = CallingConvention.Cdecl)]
    private static extern IntPtr scan_hardware();

    [DllImport("libhardware_scanner.so", CallingConvention = CallingConvention.Cdecl)]
    private static extern void free_string(IntPtr s);

    static void Main()
    {
        Console.WriteLine("=== Hardware Scanner (C#) ===");
        
        // Вызов функции из Rust
        IntPtr result = scan_hardware();
        string json = Marshal.PtrToStringAnsi(result);
        
        Console.WriteLine("Hardware Info (JSON): " + json);
        
        // Освобождение памяти
        free_string(result);
    }
}
