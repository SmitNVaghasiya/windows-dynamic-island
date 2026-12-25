//! Adapted from PixelPerch (MIT, Copyright (c) 2026 Rover1218), see NOTICE.

pub struct Page {
    pub name: &'static str,
    /// Other words for it, with commas between.
    pub also: &'static str,
    pub address: &'static str,
}

const fn page(name: &'static str, also: &'static str, address: &'static str) -> Page {
    Page {
        name,
        also,
        address,
    }
}

pub const PAGES: &[Page] = &[
    page("Settings", "windows settings,control panel", "ms-settings:"),
    page(
        "Display",
        "screen,resolution,scale,monitor",
        "ms-settings:display",
    ),
    page("Night light", "blue light,warm", "ms-settings:nightlight"),
    page("Sound", "volume,speakers,audio,output", "ms-settings:sound"),
    page(
        "Microphone",
        "mic,input,recording",
        "ms-settings:privacy-microphone",
    ),
    page("Volume mixer", "app volume", "ms-settings:apps-volume"),
    page(
        "Notifications",
        "do not disturb,focus",
        "ms-settings:notifications",
    ),
    page(
        "Power and battery",
        "sleep,energy saver,power mode",
        "ms-settings:powersleep",
    ),
    page(
        "Storage",
        "disk space,free up,clean",
        "ms-settings:storagesense",
    ),
    page(
        "Multitasking",
        "snap,desktops,alt tab",
        "ms-settings:multitasking",
    ),
    page(
        "Clipboard settings",
        "clipboard history",
        "ms-settings:clipboard",
    ),
    page("Remote Desktop", "rdp", "ms-settings:remotedesktop"),
    page(
        "About this PC",
        "pc name,version,ram,processor,specs",
        "ms-settings:about",
    ),
    page(
        "Bluetooth and devices",
        "bluetooth,headphones,pair",
        "ms-settings:bluetooth",
    ),
    page(
        "Printers and scanners",
        "print,scan",
        "ms-settings:printers",
    ),
    page("Mouse", "pointer speed,scroll", "ms-settings:mousetouchpad"),
    page(
        "Touchpad",
        "gestures,trackpad",
        "ms-settings:devices-touchpad",
    ),
    page("Typing", "keyboard,autocorrect", "ms-settings:typing"),
    page("Camera", "webcam", "ms-settings:camera"),
    page(
        "Network and internet",
        "internet,ethernet",
        "ms-settings:network-status",
    ),
    page("Wi-Fi", "wifi,wireless", "ms-settings:network-wifi"),
    page("VPN", "", "ms-settings:network-vpn"),
    page(
        "Mobile hotspot",
        "tethering,share internet",
        "ms-settings:network-mobilehotspot",
    ),
    page(
        "Airplane mode",
        "flight mode",
        "ms-settings:network-airplanemode",
    ),
    page("Data usage", "", "ms-settings:datausage"),
    page(
        "Background",
        "wallpaper,desktop picture",
        "ms-settings:personalization-background",
    ),
    page(
        "Colors",
        "dark mode,light mode,accent,transparency",
        "ms-settings:colors",
    ),
    page("Themes", "desktop icons", "ms-settings:themes"),
    page("Lock screen", "screen saver", "ms-settings:lockscreen"),
    page(
        "Start settings",
        "start menu",
        "ms-settings:personalization-start",
    ),
    page("Taskbar settings", "taskbar", "ms-settings:taskbar"),
    page("Fonts", "typeface", "ms-settings:fonts"),
    page(
        "Installed apps",
        "uninstall,remove app,programs,add or remove programs,apps and features",
        "ms-settings:appsfeatures",
    ),
    page(
        "Default apps",
        "default browser,open with",
        "ms-settings:defaultapps",
    ),
    page(
        "Startup apps",
        "autostart,open at sign in",
        "ms-settings:startupapps",
    ),
    page(
        "Your info",
        "account,profile picture",
        "ms-settings:yourinfo",
    ),
    page(
        "Sign-in options",
        "password,pin,fingerprint,face",
        "ms-settings:signinoptions",
    ),
    page(
        "Date and time",
        "clock,time zone",
        "ms-settings:dateandtime",
    ),
    page(
        "Language and region",
        "keyboard language",
        "ms-settings:regionlanguage",
    ),
    page("Game Mode", "gaming", "ms-settings:gaming-gamemode"),
    page(
        "Accessibility",
        "ease of access",
        "ms-settings:easeofaccess",
    ),
    page(
        "Text size",
        "bigger text",
        "ms-settings:easeofaccess-display",
    ),
    page("Magnifier", "zoom", "ms-settings:easeofaccess-magnifier"),
    page("Privacy and security", "permissions", "ms-settings:privacy"),
    page(
        "Windows Security",
        "virus,antivirus,defender,firewall",
        "windowsdefender:",
    ),
    page("Location", "gps", "ms-settings:privacy-location"),
    page("Windows Update", "updates", "ms-settings:windowsupdate"),
    page("Recovery", "reset this pc", "ms-settings:recovery"),
    page("Troubleshoot", "fix problems", "ms-settings:troubleshoot"),
    page(
        "Activation",
        "product key,license",
        "ms-settings:activation",
    ),
];

/// Windows' own tools that its app list leaves out: the address is a file in
/// its System32 folder. Services, Event Viewer and the like are in that list.
pub const TOOLS: &[Page] = &[
    page(
        "Device Manager",
        "devmgmt.msc,drivers,hardware",
        "devmgmt.msc",
    ),
    page(
        "Disk Management",
        "diskmgmt.msc,partitions,format a drive,drive letter",
        "diskmgmt.msc",
    ),
    page(
        "Environment variables",
        "path variable,system variables,advanced system settings",
        "SystemPropertiesAdvanced.exe",
    ),
    page(
        "System properties",
        "sysdm.cpl,computer name,domain",
        "sysdm.cpl",
    ),
    page(
        "Windows features",
        "optionalfeatures,turn windows features on or off,hyper-v,wsl",
        "OptionalFeatures.exe",
    ),
    page(
        "Programs and Features",
        "appwiz.cpl,add or remove programs,uninstall a program",
        "appwiz.cpl",
    ),
    page(
        "Network connections",
        "ncpa.cpl,network adapters",
        "ncpa.cpl",
    ),
    page(
        "Sound devices",
        "mmsys.cpl,playback devices,recording devices",
        "mmsys.cpl",
    ),
    page("Power plans", "powercfg.cpl,power options", "powercfg.cpl"),
    // Not in Windows Home.
    page(
        "Group Policy",
        "gpedit.msc,local group policy editor",
        "gpedit.msc",
    ),
    page("Local Security Policy", "secpol.msc", "secpol.msc"),
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_page_has_an_address_of_its_own() {
        let mut seen = std::collections::HashSet::new();
        for p in PAGES.iter().chain(TOOLS) {
            assert!(!p.name.is_empty() && seen.insert(p.address), "{}", p.name);
        }
        assert!(
            TOOLS
                .iter()
                .all(|t| !t.address.contains(['\\', '/', ':', ' ']))
        );
    }
}
