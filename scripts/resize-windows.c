// Вспомогательная программа только для теста в отдельном профиле Wine.
// Меняем размер окна через Windows, чтобы WebView2 получил событие WM_SIZE.
#include <windows.h>
#include <stdio.h>
#include <stdlib.h>

int main(int argc, char **argv) {
    if (argc != 3) return 1;
    HWND window = FindWindowW(NULL, L"Rusty Bolt");
    RECT outer, client;
    if (!window || !GetWindowRect(window, &outer) || !GetClientRect(window, &client)) {
        fprintf(stderr, "Rusty Bolt window not found\n");
        return 1;
    }
    int width = atoi(argv[1]);
    int height = atoi(argv[2]);
    int frameWidth = outer.right - outer.left - client.right;
    int frameHeight = outer.bottom - outer.top - client.bottom;
    if (!SetWindowPos(window, NULL, 0, 0, width + frameWidth, height + frameHeight,
                      SWP_NOMOVE | SWP_NOZORDER | SWP_NOACTIVATE)) return 1;
    return 0;
}
