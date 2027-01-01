// Shows a bug in Windows: every desktop that is created and closed again leaves something behind in the window manager
// (dwm.exe). It uses more memory, and needs more time for each image on the screen. After thousands of desktops, everything
// on the screen stutters. Closing this app doesn't help. Signing out does, and so does this as an administrator. Windows starts
// dwm.exe again by itself, and the other programs stay open:
//     taskkill /f /im dwm.exe
//
// Show-DwmDesktopLeak.ps1 builds it and runs it. To do that yourself, build it in the Developer PowerShell for Visual Studio:
//     cl /std:c++20 /EHsc /W4 main.cpp
//
// Run it. Without a number, it only says what it does:
//     .\main.exe 5     creates 5 x 1000 desktops
//     .\main.exe 0     creates none, and only measures dwm
//
// Save your work first, and do one of these afterwards. The more desktops there were, the more the screen stutters while
// windows move, and it can stop completely for seconds.

#include <windows.h>
#include <winternl.h>
#include <dwmapi.h>
#include <intrin.h>

#include <cstdio>
#include <cstdlib>
#include <string_view>
#include <vector>

#pragma comment(lib, "user32")
#pragma comment(lib, "ntdll")
#pragma comment(lib, "dwmapi")

constexpr int DESKTOPS_PER_ROUND = 1000;

[[noreturn]] void fail(const char* what) {
    printf("%s failed. Last error: %lu\n", what, GetLastError());
    exit(1);
}

HDESK create_desktop() {
    // Opens the desktop if it already exists.
    HDESK desktop = CreateDesktopW(L"dwm-desktop-leak", nullptr, nullptr, 0, GENERIC_ALL, nullptr);
    if (!desktop) fail("CreateDesktopW");
    return desktop;
}

// This is all it takes. There's no window and no program on the desktop.
void create_and_close_desktops() {
    for (int i = 0; i < DESKTOPS_PER_ROUND; i++) {
        if (!CloseDesktop(create_desktop())) fail("CloseDesktop");
    }
}

struct Dwm {
    ULONG64 cycles;
    SIZE_T private_bytes;
};

// dwm.exe runs as another user, so OpenProcess fails without administrator rights. This works without them.
Dwm read_dwm() {
    static std::vector<BYTE> buffer(16 << 20);
    if (NtQuerySystemInformation(SystemProcessInformation, buffer.data(), static_cast<ULONG>(buffer.size()), nullptr) < 0) {
        fail("NtQuerySystemInformation");
    }
    DWORD session = 0;
    ProcessIdToSessionId(GetCurrentProcessId(), &session);
    for (const BYTE* entry = buffer.data();;) {
        auto process = reinterpret_cast<const SYSTEM_PROCESS_INFORMATION*>(entry);
        std::wstring_view name(process->ImageName.Buffer, process->ImageName.Length / sizeof(wchar_t));
        if (name == L"dwm.exe" && process->SessionId == session) {
            // The header doesn't name this field: LARGE_INTEGER CycleTime, 24 bytes after the start.
            return {*reinterpret_cast<const ULONG64*>(entry + 24), process->PrivatePageCount};
        }
        if (process->NextEntryOffset == 0) fail("Finding dwm.exe");
        entry += process->NextEntryOffset;
    }
}

// The left-most monitor that isn't the primary one, or the primary one if there's no other.
MONITORINFO find_monitor() {
    MONITORINFO found = {sizeof(found)};
    GetMonitorInfoW(MonitorFromPoint({0, 0}, MONITOR_DEFAULTTOPRIMARY), &found);
    EnumDisplayMonitors(nullptr, nullptr, [](HMONITOR monitor, HDC, RECT*, LPARAM parameter) -> BOOL {
        auto& found = *reinterpret_cast<MONITORINFO*>(parameter);
        MONITORINFO info = {sizeof(info)};
        GetMonitorInfoW(monitor, &info);
        bool is_better = (found.dwFlags & MONITORINFOF_PRIMARY) || info.rcWork.left < found.rcWork.left;
        if (!(info.dwFlags & MONITORINFOF_PRIMARY) && is_better) found = info;
        return TRUE;
    }, reinterpret_cast<LPARAM>(&found));
    return found;
}

// Moves a small window for a few seconds, so that dwm has the same work to do in each image.
void measure(const char* title) {
    MONITORINFO monitor = find_monitor();
    HWND window = CreateWindowExW(WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE | WS_EX_TOPMOST, L"STATIC", nullptr, WS_POPUP | WS_VISIBLE,
        monitor.rcWork.left, monitor.rcWork.top, 100, 100, nullptr, nullptr, nullptr, nullptr);
    if (!window) fail("CreateWindowExW");
    Sleep(1000);

    Dwm before = read_dwm();
    ULONG64 clock = __rdtsc(), start = GetTickCount64(), elapsed;
    int images = 0;
    for (; (elapsed = GetTickCount64() - start) < 3000; images++) {
        MSG message;
        while (PeekMessageW(&message, nullptr, 0, 0, PM_REMOVE)) DispatchMessageW(&message);
        SetWindowPos(window, nullptr, monitor.rcWork.left + images % 500, monitor.rcWork.top, 0, 0,
            SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE);
        DwmFlush();  // Waits for the next image.
    }
    Dwm after = read_dwm();
    double cores = static_cast<double>(after.cycles - before.cycles) / static_cast<double>(__rdtsc() - clock);
    DestroyWindow(window);

    printf("%-52s %7.1f MB %9.2f ms %11.0f\n", title, after.private_bytes / 1048576.0, cores * elapsed / images,
        images * 1000.0 / elapsed);
}

int main(int argc, char** argv) {
    if (argc < 2) {
        printf("This creates and closes thousands of desktops, which slows down the screen until you sign out or restart dwm.\n"
            "Save your work first. Then start it with a number: main.exe 5 creates 5 x %d desktops.\n", DESKTOPS_PER_ROUND);
        return 0;
    }
    int rounds = atoi(argv[1]);
    printf("%-52s %10s %12s %11s\n", "", "dwm memory", "dwm / image", "images / s");
    measure(rounds == 0 ? "Now" : "Start");
    if (rounds == 0) return 0;

    // With one more handle, the desktop stays there the whole time. Then nothing is left behind.
    HDESK open = create_desktop();
    create_and_close_desktops();
    CloseDesktop(open);
    measure("Control: the same calls, but the desktop stays open");

    for (int round = 1; round <= rounds; round++) {
        create_and_close_desktops();
        char title[64];
        snprintf(title, sizeof(title), "%d desktops created and closed", round * DESKTOPS_PER_ROUND);
        measure(title);
    }
}
