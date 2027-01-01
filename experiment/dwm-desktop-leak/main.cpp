/*

# Bug description

After creating and destroying many desktops with CreateDesktopW/CloseDesktop, the system stutters
significantly until Desktop Window Manager (dwm.exe) is manually restarted. This doesn't happen if
another handle keeps the desktop open, because then the desktop is never destroyed.

# Reproduction steps

1. Open "Developer Command Prompt for VS".
2. Build the app with `cl main.cpp`.
3. Run the app with `.\main.exe`.
4. Observe that opening/closing the Start Menu is laggy.
5. Restart dwm.exe with `taskkill /f /im dwm.exe`.
6. Observe that opening/closing the Start Menu is smooth again.

# Expected output

     0 desktops created and destroyed:  240.00 DwmFlush calls per second
  1000 desktops created and destroyed:  240.00 DwmFlush calls per second
  2000 desktops created and destroyed:  240.00 DwmFlush calls per second
  3000 desktops created and destroyed:  240.00 DwmFlush calls per second
  4000 desktops created and destroyed:  240.00 DwmFlush calls per second
  5000 desktops created and destroyed:  240.00 DwmFlush calls per second
  6000 desktops created and destroyed:  240.00 DwmFlush calls per second
  7000 desktops created and destroyed:  240.00 DwmFlush calls per second
  8000 desktops created and destroyed:  240.00 DwmFlush calls per second
  9000 desktops created and destroyed:  240.00 DwmFlush calls per second

# Actual output

     0 desktops created and destroyed:  240.67 DwmFlush calls per second
  1000 desktops created and destroyed:  239.67 DwmFlush calls per second
  2000 desktops created and destroyed:  239.00 DwmFlush calls per second
  3000 desktops created and destroyed:  238.67 DwmFlush calls per second
  4000 desktops created and destroyed:  222.33 DwmFlush calls per second
  5000 desktops created and destroyed:  148.67 DwmFlush calls per second
  6000 desktops created and destroyed:   86.33 DwmFlush calls per second
  7000 desktops created and destroyed:   31.67 DwmFlush calls per second
  8000 desktops created and destroyed:    0.31 DwmFlush calls per second
  9000 desktops created and destroyed:    0.27 DwmFlush calls per second

# Machine specs

This was tested on a machine with:

- Windows 11 build 26300.10251
- Intel Core Ultra 9 275HX
- NVIDIA GeForce RTX 5090 Laptop GPU, driver version 32.0.16.2147
- 240 Hz display

*/

#include <windows.h>

#include <dwmapi.h>
#include <stdio.h>
#include <stdlib.h>

#pragma comment(lib, "user32.lib")
#pragma comment(lib, "gdi32.lib")
#pragma comment(lib, "dwmapi.lib")

constexpr UINT32 NUM_DESKTOPS = 9000;

[[noreturn]] void ExitWithError(LPCWSTR functionName, DWORD error)
{
    wprintf(L"%s failed: 0x%08lX\n", functionName, error);
    exit(1);
}

void PrintFlushesPerSecond(HWND hwnd, UINT32 numOperations)
{
    Sleep(1000);

    int flushes = 0;
    ULONGLONG elapsed = 0;
    ULONGLONG startTime = GetTickCount64();
    while (elapsed < 3000)
    {
        MSG msg;
        while (PeekMessageW(&msg, nullptr, 0, 0, PM_REMOVE))
        {
            TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }

        SetWindowPos(hwnd, nullptr, flushes % 500, 0, 0, 0, SWP_NOSIZE | SWP_NOZORDER);
        HRESULT hr = DwmFlush();
        if (FAILED(hr))
        {
            ExitWithError(L"DwmFlush", hr);
        }
        flushes++;
        elapsed = GetTickCount64() - startTime;
    }
    double fps = flushes * 1000.0 / elapsed;

    wprintf(L"%6u desktops created and destroyed: %7.2f DwmFlush calls per second\n", numOperations, fps);
}

int wmain()
{
    WNDCLASSW wc = {};
    wc.lpfnWndProc = DefWindowProcW;
    wc.hInstance = GetModuleHandleW(nullptr);
    wc.hbrBackground = CreateSolidBrush(RGB(255, 0, 255));
    wc.lpszClassName = L"MagentaSquare";
    RegisterClassW(&wc);

    HWND hwnd = CreateWindowExW(WS_EX_TOPMOST, wc.lpszClassName, nullptr, WS_POPUP | WS_VISIBLE, 0, 0, 100, 100,
                                nullptr, nullptr, wc.hInstance, nullptr);
    if (hwnd == nullptr)
    {
        ExitWithError(L"CreateWindowExW", GetLastError());
    }

    // No other process uses this name, so no other process can keep the desktop open.
    WCHAR desktopName[32];
    swprintf_s(desktopName, L"TestDesktop-%lu", GetCurrentProcessId());

    for (UINT32 i = 0; i < NUM_DESKTOPS; i++)
    {
        if (i % 1000 == 0)
        {
            PrintFlushesPerSecond(hwnd, i);
        }
        HDESK hDesktop = CreateDesktopW(desktopName, nullptr, nullptr, 0, DESKTOP_CREATEWINDOW, nullptr);
        if (hDesktop == nullptr)
        {
            ExitWithError(L"CreateDesktopW", GetLastError());
        }
        if (!CloseDesktop(hDesktop))
        {
            ExitWithError(L"CloseDesktop", GetLastError());
        }
    }
    PrintFlushesPerSecond(hwnd, NUM_DESKTOPS);

    DestroyWindow(hwnd);
    return 0;
}
