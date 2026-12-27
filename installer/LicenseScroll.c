#include <windows.h>
#include <richedit.h>
#include <wchar.h>

#ifndef _M_IX86
#error LicenseScroll must be compiled for the x86 NSIS host.
#endif

static HWND agree_button;

static BOOL CALLBACK find_license(HWND window, LPARAM result) {
    wchar_t class_name[64];
    if (GetClassNameW(window, class_name, ARRAYSIZE(class_name)) &&
        _wcsnicmp(class_name, L"RichEdit", 8) == 0) {
        *(HWND *)result = window;
        return FALSE;
    }
    return TRUE;
}

static VOID CALLBACK check_scroll(HWND license, UINT message, UINT_PTR timer, DWORD time) {
    RECT text_area;
    SendMessageW(license, EM_GETRECT, 0, (LPARAM)&text_area);
    if (text_area.bottom <= text_area.top) return;

    POINTL bottom = {text_area.left, text_area.bottom - 1};
    LRESULT character = SendMessageW(license, EM_CHARFROMPOS, 0, (LPARAM)&bottom);
    LRESULT visible_line = SendMessageW(license, EM_EXLINEFROMCHAR, 0, character);
    LRESULT line_count = SendMessageW(license, EM_GETLINECOUNT, 0, 0);
    if (character >= 0 && line_count > 0 && visible_line == line_count - 1) {
        KillTimer(license, timer);
        EnableWindow(agree_button, TRUE);
    }
}

/* Exported as Watch by build-installer.cmd for the standard x86 NSIS host. */
void __cdecl Watch(HWND wizard) {
    HWND license = NULL;
    agree_button = GetDlgItem(wizard, IDOK);
    if (!agree_button) return;
    /* Do not leave an enabled agreement button if the expected control
       cannot be found or timer initialization fails. */
    EnableWindow(agree_button, FALSE);
    EnumChildWindows(wizard, find_license, (LPARAM)&license);
    if (license) {
        SetTimer(license, 1, 100, check_scroll);
    }
}
