//! The input devices plugged in, by their USB ids, without opening any of them: Windows keeps the
//! list for raw input, so asking costs microseconds.
use windows_sys::Win32::UI::Input::{
    GetRawInputDeviceInfoW, GetRawInputDeviceList, RAWINPUTDEVICELIST, RID_DEVICE_INFO,
    RIDI_DEVICEINFO, RIM_TYPEHID,
};

/// Whether a device other than a mouse or a keyboard has a vendor and product `wanted` takes; true
/// when Windows doesn't answer.
pub fn any(wanted: impl Fn(u16, u16) -> bool) -> bool {
    const EACH: u32 = size_of::<RAWINPUTDEVICELIST>() as u32;
    let mut count = 0;
    // SAFETY: with no list to fill, only `count` is written.
    if unsafe { GetRawInputDeviceList(std::ptr::null_mut(), &mut count, EACH) } != 0 {
        return true;
    }
    // A few more, for one plugged in meanwhile.
    count += 8;
    // SAFETY: an all-zero entry is a valid value of this plain C struct.
    let mut list: Vec<RAWINPUTDEVICELIST> = vec![unsafe { std::mem::zeroed() }; count as usize];
    // SAFETY: `list` holds the `count` entries of `EACH` bytes it says it does.
    let found = unsafe { GetRawInputDeviceList(list.as_mut_ptr(), &mut count, EACH) };
    if found == u32::MAX {
        return true;
    }
    list.iter()
        .take(found as usize)
        .filter(|device| device.dwType == RIM_TYPEHID)
        .any(|device| {
            // SAFETY: as above; `cbSize` is the one field the call reads.
            let mut info: RID_DEVICE_INFO = unsafe { std::mem::zeroed() };
            info.cbSize = size_of::<RID_DEVICE_INFO>() as u32;
            let mut size = info.cbSize;
            // SAFETY: `info` is the structure RIDI_DEVICEINFO fills, `size` its size.
            let got = unsafe {
                GetRawInputDeviceInfoW(
                    device.hDevice,
                    RIDI_DEVICEINFO,
                    (&raw mut info).cast(),
                    &mut size,
                )
            };
            if got == 0 || got == u32::MAX {
                return false;
            }
            // SAFETY: `hid` is what a device of RIM_TYPEHID fills.
            let hid = unsafe { info.Anonymous.hid };
            wanted(hid.dwVendorId as u16, hid.dwProductId as u16)
        })
}
