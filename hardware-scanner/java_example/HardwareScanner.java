import com.sun.jna.Library;
import com.sun.jna.Native;
import com.sun.jna.Pointer;

public class HardwareScanner {
    
    // Интерфейс для подключения к Rust библиотеке
    public interface HardwareScannerLib extends Library {
        HardwareScannerLib INSTANCE = Native.load("hardware_scanner", HardwareScannerLib.class);
        Pointer scan_hardware();
        void free_string(Pointer s);
    }

    public static void main(String[] args) {
        System.out.println("=== Hardware Scanner (Java) ===");
        
        // Вызов функции из Rust
        Pointer result = HardwareScannerLib.INSTANCE.scan_hardware();
        String json = result.getString(0);
        
        System.out.println("Hardware Info (JSON): " + json);
        
        // Освобождение памяти
        HardwareScannerLib.INSTANCE.free_string(result);
    }
}
