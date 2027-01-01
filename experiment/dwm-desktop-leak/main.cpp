// Windows bug: every desktop that is created and closed leaves something behind in dwm.exe, which makes it slower.
// After thousands of desktops, the whole screen stutters, even after this app has ended.
//
// Run this in the Developer PowerShell for Visual Studio. Save your work first:
//     cl main.cpp
//     .\main.exe
//
// To fix the screen afterwards, sign out, or run this as an administrator:
//     taskkill /f /im dwm.exe
//
// Nothing is left behind if another handle keeps the desktop open the whole time.

#include <windows.h>
#include <dwmapi.h>
#include <stdio.h>

#pragma comment(lib, "user32")
#pragma comment(lib, "dwmapi")

// Moves a small window for 3 seconds. dwm has to draw a new frame each time.
int measure_frames_per_second() {
    HWND window = CreateWindowExW(WS_EX_TOPMOST, L"STATIC", nullptr, WS_POPUP | WS_VISIBLE, 0, 0, 100, 100,
        nullptr, nullptr, nullptr, nullptr);
    Sleep(1000);

    int frames = 0;
    for (ULONGLONG start = GetTickCount64(); GetTickCount64() - start < 3000; frames++) {
        MSG message;
        while (PeekMessageW(&message, nullptr, 0, 0, PM_REMOVE)) DispatchMessageW(&message);
        SetWindowPos(window, nullptr, frames % 500, 0, 0, 0, SWP_NOSIZE | SWP_NOZORDER);
        DwmFlush();  // Waits for the next frame.
    }
    DestroyWindow(window);
    return frames / 3;
}

int main() {
    for (int i = 0; i <= 10000; i++) {
        if (i % 1000 == 0) printf("%5d desktops: %3d frames per second\n", i, measure_frames_per_second());

        // This is the bug. There's no window and no program on the desktop.
        HDESK desktop = CreateDesktopW(L"leak", nullptr, nullptr, 0, GENERIC_ALL, nullptr);
        if (!desktop) {
            printf("CreateDesktopW failed: %lu\n", GetLastError());
            return 1;
        }
        CloseDesktop(desktop);
    }
}
