/*

# Bug description

After creating and destroying many desktops with CreateDesktopW/CloseDesktop, the system stutters
significantly until Desktop Window Manager (dwm.exe) is manually restarted.

# Reproduction steps

1. Open "Developer Command Prompt for VS".
2. Build the app with `cl main.cpp`.
3. Run the app with `.\main.exe`.
4. Observe that opening/closing the Start Menu is laggy.
5. Restart dwm.exe with `taskkill /f /im dwm.exe`.
6. Observe that opening/closing the Start Menu is smooth again.

# Expected output

     0 desktops created and destroyed: 240 frames per second
  1000 desktops created and destroyed: 240 frames per second
  2000 desktops created and destroyed: 240 frames per second
  3000 desktops created and destroyed: 240 frames per second
  4000 desktops created and destroyed: 240 frames per second
  5000 desktops created and destroyed: 240 frames per second
  6000 desktops created and destroyed: 240 frames per second
  7000 desktops created and destroyed: 240 frames per second
  8000 desktops created and destroyed: 240 frames per second
  9000 desktops created and destroyed: 240 frames per second

# Actual output

     0 desktops created and destroyed: 240 frames per second
  1000 desktops created and destroyed: 239 frames per second
  2000 desktops created and destroyed: 239 frames per second
  3000 desktops created and destroyed: 236 frames per second
  4000 desktops created and destroyed: 232 frames per second
  5000 desktops created and destroyed: 169 frames per second
  6000 desktops created and destroyed:  98 frames per second
  7000 desktops created and destroyed:  24 frames per second
  8000 desktops created and destroyed:   0 frames per second
  9000 desktops created and destroyed:   0 frames per second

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

// Prints the error and ends the app.
[[noreturn]] void ExitWithError(LPCWSTR functionName, DWORD error)
{
    wprintf(L"%s failed: 0x%08lX\n", functionName, error);
    exit(1);
}

// Moves the window for at least 3 seconds, so that DWM has to draw new frames. DwmFlush blocks until the next present,
// so this normally returns the refresh rate of the display.
double MeasureFlushesPerSecond(HWND hwnd)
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
    return flushes * 1000.0 / elapsed;
}

HDESK CreateTestDesktop(LPCWSTR desktopName)
{
    HDESK hDesktop = CreateDesktopW(desktopName, nullptr, nullptr, 0, DESKTOP_CREATEWINDOW, nullptr);
    if (hDesktop == nullptr)
    {
        ExitWithError(L"CreateDesktopW", GetLastError());
    }
    return hDesktop;
}

void CloseTestDesktop(HDESK hDesktop)
{
    if (!CloseDesktop(hDesktop))
    {
        ExitWithError(L"CloseDesktop", GetLastError());
    }
}

void RunTest(HWND hwnd, LPCWSTR desktopName)
{
    for (UINT32 i = 0;; i++)
    {
        if (i % 1000 == 0)
        {
            wprintf(L"%6u x CreateDesktopW + CloseDesktop: %5.1f DwmFlush calls per second\n", i,
                    MeasureFlushesPerSecond(hwnd));
        }
        if (i == NUM_DESKTOPS)
        {
            return;
        }
        CloseTestDesktop(CreateTestDesktop(desktopName));
    }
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

    wprintf(L"Control: another handle keeps the desktop open, so the calls only open and close it\n");
    HDESK hDesktop = CreateTestDesktop(desktopName);
    RunTest(hwnd, desktopName);
    CloseTestDesktop(hDesktop);

    wprintf(L"\nBug: the calls create and destroy a desktop each time\n");
    RunTest(hwnd, desktopName);

    DestroyWindow(hwnd);
    return 0;
}
