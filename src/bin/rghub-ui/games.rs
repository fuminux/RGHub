//! Игровые пресеты: каталог верифицированных игр, сканирование запущенных
//! процессов и фоновое отслеживание активного окна (Win32 FFI).

use crate::UserEvent;
use serde_json::{json, Value};
use std::collections::{HashMap, HashSet};
use std::ffi::c_void;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::thread::{self, JoinHandle};
use std::time::Duration;
use tao::event_loop::EventLoopProxy;

type Handle = *mut c_void;
type Hwnd = *mut c_void;
type Bool = i32;

const TH32CS_SNAPPROCESS: u32 = 0x0000_0002;
const PROCESS_QUERY_LIMITED_INFORMATION: u32 = 0x0000_1000;
const INVALID_HANDLE_VALUE: isize = -1;

#[repr(C)]
struct ProcessEntry32W {
    dw_size: u32,
    cnt_usage: u32,
    th32_process_id: u32,
    th32_default_heap_id: usize,
    th32_module_id: u32,
    cnt_threads: u32,
    th32_parent_process_id: u32,
    pc_pri_class_base: i32,
    dw_flags: u32,
    sz_exe_file: [u16; 260],
}

#[link(name = "kernel32")]
unsafe extern "system" {
    fn CreateToolhelp32Snapshot(flags: u32, th32_process_id: u32) -> Handle;
    fn Process32FirstW(snapshot: Handle, entry: *mut ProcessEntry32W) -> Bool;
    fn Process32NextW(snapshot: Handle, entry: *mut ProcessEntry32W) -> Bool;
    fn OpenProcess(access: u32, inherit: Bool, pid: u32) -> Handle;
    fn QueryFullProcessImageNameW(
        process: Handle,
        flags: u32,
        exe_name: *mut u16,
        size: *mut u32,
    ) -> Bool;
    fn CloseHandle(h: Handle) -> Bool;
    fn GetCurrentProcessId() -> u32;
}

#[link(name = "user32")]
unsafe extern "system" {
    fn GetForegroundWindow() -> Hwnd;
    fn GetWindowThreadProcessId(hwnd: Hwnd, pid: *mut u32) -> u32;
    fn EnumWindows(
        cb: unsafe extern "system" fn(Hwnd, *mut c_void) -> Bool,
        lparam: *mut c_void,
    ) -> Bool;
    fn IsWindowVisible(hwnd: Hwnd) -> Bool;
    fn GetWindowTextW(hwnd: Hwnd, text: *mut u16, max_count: i32) -> i32;
    fn GetWindowTextLengthW(hwnd: Hwnd) -> i32;
}

pub struct VerifiedGame {
    pub exe: &'static str,
    pub name: &'static str,
    pub category: &'static str,
}

/// Встроенный список популярных верифицированных игр (ключи `exe` — в нижнем регистре).
pub const VERIFIED_GAMES: &[VerifiedGame] = &[
    // Шутеры и батл-рояли
    VerifiedGame { exe: "r5apex.exe", name: "Apex Legends", category: "Шутер" },
    VerifiedGame { exe: "r5apex_dx12.exe", name: "Apex Legends", category: "Шутер" },
    VerifiedGame { exe: "valorant-win64-shipping.exe", name: "VALORANT", category: "Тактика" },
    VerifiedGame { exe: "valorant.exe", name: "VALORANT", category: "Тактика" },
    VerifiedGame { exe: "cs2.exe", name: "Counter-Strike 2", category: "Тактика" },
    VerifiedGame { exe: "csgo.exe", name: "Counter-Strike: GO", category: "Тактика" },
    VerifiedGame { exe: "overwatch.exe", name: "Overwatch 2", category: "Шутер" },
    VerifiedGame { exe: "fortniteclient-win64-shipping.exe", name: "Fortnite", category: "Battle Royale" },
    VerifiedGame { exe: "rainbowsix.exe", name: "Rainbow Six Siege", category: "Тактика" },
    VerifiedGame { exe: "rainbowsix_vulkan.exe", name: "Rainbow Six Siege", category: "Тактика" },
    VerifiedGame { exe: "rainbowsix_dx11.exe", name: "Rainbow Six Siege", category: "Тактика" },
    VerifiedGame { exe: "cod.exe", name: "Call of Duty", category: "Шутер" },
    VerifiedGame { exe: "modernwarfare.exe", name: "Call of Duty: MW", category: "Шутер" },
    VerifiedGame { exe: "blackops6.exe", name: "Call of Duty: Black Ops 6", category: "Шутер" },
    VerifiedGame { exe: "blackopscoldwar.exe", name: "Call of Duty: Cold War", category: "Шутер" },
    VerifiedGame { exe: "warzone.exe", name: "Call of Duty: Warzone", category: "Battle Royale" },
    VerifiedGame { exe: "tslgame.exe", name: "PUBG: Battlegrounds", category: "Battle Royale" },
    VerifiedGame { exe: "escapefromtarkov.exe", name: "Escape from Tarkov", category: "Extraction" },
    VerifiedGame { exe: "escapefromtarkovarena.exe", name: "Tarkov: Arena", category: "Тактика" },
    VerifiedGame { exe: "discovery.exe", name: "THE FINALS", category: "Шутер" },
    VerifiedGame { exe: "discovery-e.exe", name: "THE FINALS", category: "Шутер" },
    VerifiedGame { exe: "marvel-win64-shipping.exe", name: "Marvel Rivals", category: "Шутер" },
    VerifiedGame { exe: "project8.exe", name: "Deadlock", category: "Шутер" },
    VerifiedGame { exe: "destiny2.exe", name: "Destiny 2", category: "Шутер" },
    VerifiedGame { exe: "warframe.x64.exe", name: "Warframe", category: "Шутер" },
    VerifiedGame { exe: "helldivers2.exe", name: "HELLDIVERS 2", category: "Шутер" },
    VerifiedGame { exe: "tf_win64.exe", name: "Team Fortress 2", category: "Шутер" },
    VerifiedGame { exe: "left4dead2.exe", name: "Left 4 Dead 2", category: "Шутер" },
    VerifiedGame { exe: "titanfall2.exe", name: "Titanfall 2", category: "Шутер" },
    VerifiedGame { exe: "bf2042.exe", name: "Battlefield 2042", category: "Шутер" },
    VerifiedGame { exe: "bfv.exe", name: "Battlefield V", category: "Шутер" },
    VerifiedGame { exe: "bf1.exe", name: "Battlefield 1", category: "Шутер" },
    VerifiedGame { exe: "bf4.exe", name: "Battlefield 4", category: "Шутер" },
    VerifiedGame { exe: "bf6.exe", name: "Battlefield 6", category: "Шутер" },
    VerifiedGame { exe: "huntgame.exe", name: "Hunt: Showdown", category: "Extraction" },
    VerifiedGame { exe: "deltaforceclient-win64-shipping.exe", name: "Delta Force", category: "Шутер" },
    VerifiedGame { exe: "uagame.exe", name: "Arena Breakout: Infinite", category: "Extraction" },
    VerifiedGame { exe: "readyornot-win64-shipping.exe", name: "Ready or Not", category: "Тактика" },
    VerifiedGame { exe: "squadgame.exe", name: "Squad", category: "Тактика" },
    VerifiedGame { exe: "arma3_x64.exe", name: "Arma 3", category: "Тактика" },
    VerifiedGame { exe: "armareforgersteam.exe", name: "Arma Reforger", category: "Тактика" },
    VerifiedGame { exe: "insurgencyclient-win64-shipping.exe", name: "Insurgency: Sandstorm", category: "Тактика" },
    VerifiedGame { exe: "doometernalx64vk.exe", name: "DOOM Eternal", category: "Шутер" },
    VerifiedGame { exe: "doomthedarkages.exe", name: "DOOM: The Dark Ages", category: "Шутер" },
    VerifiedGame { exe: "fsd-win64-shipping.exe", name: "Deep Rock Galactic", category: "Кооп" },
    VerifiedGame { exe: "payday3client-win64-shipping.exe", name: "PAYDAY 3", category: "Кооп" },
    VerifiedGame { exe: "payday2_win32_release.exe", name: "PAYDAY 2", category: "Кооп" },
    VerifiedGame { exe: "stalker2-win64-shipping.exe", name: "S.T.A.L.K.E.R. 2", category: "Шутер" },
    VerifiedGame { exe: "metroexodus.exe", name: "Metro Exodus", category: "Шутер" },
    VerifiedGame { exe: "atomicheart-win64-shipping.exe", name: "Atomic Heart", category: "Шутер" },
    VerifiedGame { exe: "stalcraftw.exe", name: "STALCRAFT: X", category: "Шутер" },
    VerifiedGame { exe: "borderlands3.exe", name: "Borderlands 3", category: "Шутер" },
    VerifiedGame { exe: "haloinfinite.exe", name: "Halo Infinite", category: "Шутер" },
    VerifiedGame { exe: "splitgate.exe", name: "Splitgate", category: "Шутер" },
    VerifiedGame { exe: "quakechampions.exe", name: "Quake Champions", category: "Шутер" },
    VerifiedGame { exe: "crossfire.exe", name: "CrossFire", category: "Шутер" },
    // Аим-тренеры
    VerifiedGame { exe: "aimlab_tb.exe", name: "Aim Lab", category: "Аим" },
    VerifiedGame { exe: "fpsaimtrainer-win64-shipping.exe", name: "KovaaK's", category: "Аим" },
    VerifiedGame { exe: "osu!.exe", name: "osu!", category: "Ритм" },
    // MOBA / соревновательные
    VerifiedGame { exe: "dota2.exe", name: "Dota 2", category: "MOBA" },
    VerifiedGame { exe: "league of legends.exe", name: "League of Legends", category: "MOBA" },
    VerifiedGame { exe: "hemingway-win64-shipping.exe", name: "SMITE 2", category: "MOBA" },
    VerifiedGame { exe: "deadbydaylight-win64-shipping.exe", name: "Dead by Daylight", category: "Хоррор" },
    VerifiedGame { exe: "rocketleague.exe", name: "Rocket League", category: "Аркада" },
    VerifiedGame { exe: "aces.exe", name: "War Thunder", category: "Техника" },
    VerifiedGame { exe: "worldoftanks.exe", name: "World of Tanks", category: "Техника" },
    VerifiedGame { exe: "worldofwarships.exe", name: "World of Warships", category: "Техника" },
    VerifiedGame { exe: "brawlhalla.exe", name: "Brawlhalla", category: "Файтинг" },
    VerifiedGame { exe: "polaris-win64-shipping.exe", name: "TEKKEN 8", category: "Файтинг" },
    VerifiedGame { exe: "streetfighter6.exe", name: "Street Fighter 6", category: "Файтинг" },
    // Выживание и песочницы
    VerifiedGame { exe: "rustclient.exe", name: "Rust", category: "Выживание" },
    VerifiedGame { exe: "dayz_x64.exe", name: "DayZ", category: "Выживание" },
    VerifiedGame { exe: "minecraft.windows.exe", name: "Minecraft (Bedrock)", category: "Sandbox" },
    VerifiedGame { exe: "robloxplayerbeta.exe", name: "Roblox", category: "Sandbox" },
    VerifiedGame { exe: "gmod.exe", name: "Garry's Mod", category: "Sandbox" },
    VerifiedGame { exe: "palworld-win64-shipping.exe", name: "Palworld", category: "Выживание" },
    VerifiedGame { exe: "arkascended.exe", name: "ARK: Survival Ascended", category: "Выживание" },
    VerifiedGame { exe: "shootergame.exe", name: "ARK: Survival Evolved", category: "Выживание" },
    VerifiedGame { exe: "valheim.exe", name: "Valheim", category: "Выживание" },
    VerifiedGame { exe: "subnautica.exe", name: "Subnautica", category: "Выживание" },
    VerifiedGame { exe: "terraria.exe", name: "Terraria", category: "Sandbox" },
    VerifiedGame { exe: "factorygamesteam-win64-shipping.exe", name: "Satisfactory", category: "Sandbox" },
    VerifiedGame { exe: "factorygame-win64-shipping.exe", name: "Satisfactory", category: "Sandbox" },
    VerifiedGame { exe: "factorio.exe", name: "Factorio", category: "Стратегия" },
    VerifiedGame { exe: "sotgame.exe", name: "Sea of Thieves", category: "Кооп" },
    VerifiedGame { exe: "phasmophobia.exe", name: "Phasmophobia", category: "Кооп" },
    VerifiedGame { exe: "lethal company.exe", name: "Lethal Company", category: "Кооп" },
    // RPG / Action / MMO
    VerifiedGame { exe: "gta5.exe", name: "Grand Theft Auto V", category: "Action" },
    VerifiedGame { exe: "gta5_enhanced.exe", name: "Grand Theft Auto V", category: "Action" },
    VerifiedGame { exe: "rdr2.exe", name: "Red Dead Redemption 2", category: "Action" },
    VerifiedGame { exe: "cyberpunk2077.exe", name: "Cyberpunk 2077", category: "RPG" },
    VerifiedGame { exe: "witcher3.exe", name: "The Witcher 3", category: "RPG" },
    VerifiedGame { exe: "eldenring.exe", name: "Elden Ring", category: "RPG" },
    VerifiedGame { exe: "bg3.exe", name: "Baldur's Gate 3", category: "RPG" },
    VerifiedGame { exe: "bg3_dx11.exe", name: "Baldur's Gate 3", category: "RPG" },
    VerifiedGame { exe: "starfield.exe", name: "Starfield", category: "RPG" },
    VerifiedGame { exe: "skyrimse.exe", name: "Skyrim SE", category: "RPG" },
    VerifiedGame { exe: "fallout4.exe", name: "Fallout 4", category: "RPG" },
    VerifiedGame { exe: "monsterhunterwilds.exe", name: "Monster Hunter Wilds", category: "Action" },
    VerifiedGame { exe: "monsterhunterworld.exe", name: "Monster Hunter: World", category: "Action" },
    VerifiedGame { exe: "genshinimpact.exe", name: "Genshin Impact", category: "RPG" },
    VerifiedGame { exe: "starrail.exe", name: "Honkai: Star Rail", category: "RPG" },
    VerifiedGame { exe: "zenlesszonezero.exe", name: "Zenless Zone Zero", category: "Action" },
    VerifiedGame { exe: "pathofexile.exe", name: "Path of Exile", category: "ARPG" },
    VerifiedGame { exe: "pathofexilesteam.exe", name: "Path of Exile", category: "ARPG" },
    VerifiedGame { exe: "pathofexile2.exe", name: "Path of Exile 2", category: "ARPG" },
    VerifiedGame { exe: "pathofexile2steam.exe", name: "Path of Exile 2", category: "ARPG" },
    VerifiedGame { exe: "diablo iv.exe", name: "Diablo IV", category: "ARPG" },
    VerifiedGame { exe: "wow.exe", name: "World of Warcraft", category: "MMO" },
    VerifiedGame { exe: "ffxiv_dx11.exe", name: "Final Fantasy XIV", category: "MMO" },
    VerifiedGame { exe: "risk of rain 2.exe", name: "Risk of Rain 2", category: "Roguelike" },
    VerifiedGame { exe: "hades2.exe", name: "Hades II", category: "Roguelike" },
    VerifiedGame { exe: "hades.exe", name: "Hades", category: "Roguelike" },
    VerifiedGame { exe: "hollow_knight.exe", name: "Hollow Knight", category: "Action" },
    // Гонки / спорт / симуляторы
    VerifiedGame { exe: "forzahorizon5.exe", name: "Forza Horizon 5", category: "Гонки" },
    VerifiedGame { exe: "acs.exe", name: "Assetto Corsa", category: "Гонки" },
    VerifiedGame { exe: "ac2-win64-shipping.exe", name: "Assetto Corsa Comp.", category: "Гонки" },
    VerifiedGame { exe: "eurotrucks2.exe", name: "Euro Truck Simulator 2", category: "Симулятор" },
    VerifiedGame { exe: "fc25.exe", name: "EA SPORTS FC 25", category: "Спорт" },
    VerifiedGame { exe: "fc24.exe", name: "EA SPORTS FC 24", category: "Спорт" },
    VerifiedGame { exe: "crossout.exe", name: "Crossout", category: "Техника" },
];

/// Системные процессы, которые не имеет смысла показывать в ручном списке.
const SKIP_EXES: &[&str] = &[
    "[system process]",
    "system",
    "registry",
    "idle",
    "smss.exe",
    "csrss.exe",
    "wininit.exe",
    "services.exe",
    "lsass.exe",
    "lsm.exe",
    "svchost.exe",
    "fontdrvhost.exe",
    "memory compression",
    "dwm.exe",
    "sihost.exe",
    "ctfmon.exe",
    "runtimebroker.exe",
    "searchindexer.exe",
    "spoolsv.exe",
    "conhost.exe",
    "audiodg.exe",
    "msedgewebview2.exe",
    "rghub-ui.exe",
];

pub fn normalize_exe_name(raw: &str) -> String {
    let trimmed = raw.trim().trim_matches('"');
    let base = trimmed
        .rsplit(['\\', '/'])
        .next()
        .unwrap_or(trimmed);
    base.to_ascii_lowercase()
}

pub fn lookup_verified(exe_lower: &str) -> Option<&'static VerifiedGame> {
    VERIFIED_GAMES.iter().find(|g| g.exe == exe_lower)
}

/// Проверяет, подходит ли активный процесс `fg_exe` (в нижнем регистре) под пресет.
/// Для верифицированных игр дополнительно учитываются альтернативные бинарники
/// той же игры (например, `r5apex.exe` ↔ `r5apex_dx12.exe`, `bg3.exe` ↔ `bg3_dx11.exe`).
pub fn preset_matches_exe(preset_exe: &str, preset_verified: bool, fg_exe: &str) -> bool {
    if preset_exe == fg_exe {
        return true;
    }
    if preset_verified {
        if let (Some(a), Some(b)) = (lookup_verified(preset_exe), lookup_verified(fg_exe)) {
            return a.name == b.name;
        }
    }
    false
}

fn strip_exe_suffix(exe: &str) -> String {
    exe.strip_suffix(".exe")
        .or_else(|| exe.strip_suffix(".EXE"))
        .unwrap_or(exe)
        .to_string()
}

fn wide_slice_to_string(slice: &[u16]) -> String {
    let len = slice.iter().position(|&c| c == 0).unwrap_or(slice.len());
    String::from_utf16_lossy(&slice[..len])
}

fn collect_window_titles() -> HashMap<u32, String> {
    let mut map: HashMap<u32, String> = HashMap::new();
    unsafe extern "system" fn cb(hwnd: Hwnd, lparam: *mut c_void) -> Bool {
        unsafe {
            if IsWindowVisible(hwnd) == 0 {
                return 1;
            }
            let len = GetWindowTextLengthW(hwnd);
            if len <= 0 {
                return 1;
            }
            let mut pid = 0u32;
            GetWindowThreadProcessId(hwnd, &mut pid);
            if pid == 0 {
                return 1;
            }
            let mut buf = vec![0u16; (len as usize) + 1];
            let got = GetWindowTextW(hwnd, buf.as_mut_ptr(), buf.len() as i32);
            if got <= 0 {
                return 1;
            }
            let title = String::from_utf16_lossy(&buf[..got as usize])
                .trim()
                .to_string();
            if title.is_empty() {
                return 1;
            }
            let map = &mut *(lparam as *mut HashMap<u32, String>);
            map.entry(pid).or_insert(title);
        }
        1
    }
    unsafe {
        EnumWindows(cb, (&mut map as *mut HashMap<u32, String>).cast());
    }
    map
}

#[derive(Clone, Debug)]
struct ProcInfo {
    pid: u32,
    exe: String,
    exe_display: String,
    title: String,
    verified_name: Option<&'static str>,
    category: Option<&'static str>,
}

/// Сканирует все запущенные процессы Windows, выделяет верифицированные игры
/// и формирует дедуплицированный каталог для фронтенда.
pub fn scan_processes_json() -> Value {
    let my_pid = unsafe { GetCurrentProcessId() };
    let titles = collect_window_titles();
    let mut by_exe: HashMap<String, ProcInfo> = HashMap::new();

    unsafe {
        let snap = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0);
        if !snap.is_null() && snap as isize != INVALID_HANDLE_VALUE {
            let mut entry = ProcessEntry32W {
                dw_size: std::mem::size_of::<ProcessEntry32W>() as u32,
                cnt_usage: 0,
                th32_process_id: 0,
                th32_default_heap_id: 0,
                th32_module_id: 0,
                cnt_threads: 0,
                th32_parent_process_id: 0,
                pc_pri_class_base: 0,
                dw_flags: 0,
                sz_exe_file: [0u16; 260],
            };
            let mut ok = Process32FirstW(snap, &mut entry) != 0;
            while ok {
                let pid = entry.th32_process_id;
                if pid != 0 && pid != my_pid {
                    let exe_display = wide_slice_to_string(&entry.sz_exe_file);
                    let exe = exe_display.to_ascii_lowercase();
                    if !exe.is_empty() && !SKIP_EXES.contains(&exe.as_str()) {
                        let title = titles.get(&pid).cloned().unwrap_or_default();
                        let ver = lookup_verified(&exe);
                        let candidate = ProcInfo {
                            pid,
                            exe: exe.clone(),
                            exe_display,
                            title,
                            verified_name: ver.map(|v| v.name),
                            category: ver.map(|v| v.category),
                        };
                        match by_exe.get(&exe) {
                            Some(existing) if !existing.title.is_empty() || candidate.title.is_empty() => {}
                            _ => {
                                by_exe.insert(exe, candidate);
                            }
                        }
                    }
                }
                ok = Process32NextW(snap, &mut entry) != 0;
            }
            CloseHandle(snap);
        }
    }

    let mut all: Vec<ProcInfo> = by_exe.into_values().collect();
    all.sort_by(|a, b| {
        let rank = |p: &ProcInfo| {
            if p.verified_name.is_some() {
                0
            } else if !p.title.is_empty() {
                1
            } else {
                2
            }
        };
        rank(a)
            .cmp(&rank(b))
            .then_with(|| {
                let la = a.verified_name.unwrap_or(&a.exe).to_ascii_lowercase();
                let lb = b.verified_name.unwrap_or(&b.exe).to_ascii_lowercase();
                la.cmp(&lb)
            })
    });

    let running_verified: Vec<Value> = all
        .iter()
        .filter_map(|p| {
            let vname = p.verified_name?;
            Some(json!({
                "pid": p.pid,
                "exe": p.exe,
                "name": vname,
                "category": p.category.unwrap_or("Игра"),
                "title": p.title,
                "verified": true,
                "hasWindow": !p.title.is_empty(),
            }))
        })
        .collect();

    let processes: Vec<Value> = all
        .iter()
        .map(|p| {
            let name = p
                .verified_name
                .map(|s| s.to_string())
                .unwrap_or_else(|| {
                    if !p.title.is_empty() {
                        p.title.chars().take(48).collect()
                    } else {
                        strip_exe_suffix(&p.exe_display)
                    }
                });
            json!({
                "pid": p.pid,
                "exe": p.exe,
                "name": name,
                "category": p.category.unwrap_or(if !p.title.is_empty() { "Окно" } else { "Процесс" }),
                "title": p.title,
                "verified": p.verified_name.is_some(),
                "hasWindow": !p.title.is_empty(),
            })
        })
        .collect();

    let mut seen_names: HashSet<&'static str> = HashSet::new();
    let mut catalog: Vec<Value> = Vec::with_capacity(VERIFIED_GAMES.len());
    for g in VERIFIED_GAMES {
        if seen_names.insert(g.name) {
            catalog.push(json!({
                "exe": g.exe,
                "name": g.name,
                "category": g.category,
                "verified": true,
            }));
        }
    }

    json!({
        "runningVerified": running_verified,
        "processes": processes,
        "catalog": catalog,
    })
}

fn foreground_exe_name() -> Option<String> {
    unsafe {
        let hwnd = GetForegroundWindow();
        if hwnd.is_null() {
            return None;
        }
        let mut pid = 0u32;
        GetWindowThreadProcessId(hwnd, &mut pid);
        if pid == 0 {
            return None;
        }
        let proc_h = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid);
        if proc_h.is_null() {
            return None;
        }
        let mut buf = vec![0u16; 1024];
        let mut size = buf.len() as u32;
        let ok = QueryFullProcessImageNameW(proc_h, 0, buf.as_mut_ptr(), &mut size);
        CloseHandle(proc_h);
        if ok == 0 || size == 0 {
            return None;
        }
        let path = String::from_utf16_lossy(&buf[..size as usize]);
        let exe = normalize_exe_name(&path);
        if exe.is_empty() {
            None
        } else {
            Some(exe)
        }
    }
}

/// Фоновый наблюдатель за окном в фокусе.
///
/// Опрашивает `GetForegroundWindow()` каждые 250 мс и шлёт `UserEvent::ForegroundApp`
/// только при реальной смене процесса.
pub struct FocusWatcher {
    stop: Arc<AtomicBool>,
    thread: Option<JoinHandle<()>>,
}

impl FocusWatcher {
    pub fn start(proxy: EventLoopProxy<UserEvent>) -> Self {
        let stop = Arc::new(AtomicBool::new(false));
        let stop_t = Arc::clone(&stop);
        let thread = thread::spawn(move || {
            let mut last_exe: Option<String> = None;
            while !stop_t.load(Ordering::Relaxed) {
                if let Some(exe) = foreground_exe_name() {
                    if last_exe.as_deref() != Some(exe.as_str()) {
                        last_exe = Some(exe.clone());
                        let _ = proxy.send_event(UserEvent::ForegroundApp(exe));
                    }
                }
                thread::sleep(Duration::from_millis(250));
            }
        });
        FocusWatcher {
            stop,
            thread: Some(thread),
        }
    }

    pub fn stop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
        if let Some(handle) = self.thread.take() {
            let _ = handle.join();
        }
    }
}

impl Drop for FocusWatcher {
    fn drop(&mut self) {
        self.stop();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normalize_and_lookup() {
        assert_eq!(normalize_exe_name(r"C:\Games\Apex\r5apex_dx12.exe"), "r5apex_dx12.exe");
        assert_eq!(normalize_exe_name("\"CS2.EXE\""), "cs2.exe");
        assert_eq!(lookup_verified("r5apex.exe").map(|g| g.name), Some("Apex Legends"));
        assert_eq!(
            lookup_verified("valorant-win64-shipping.exe").map(|g| g.name),
            Some("VALORANT")
        );
        assert_eq!(lookup_verified("cs2.exe").map(|g| g.name), Some("Counter-Strike 2"));
        assert!(lookup_verified("notepad.exe").is_none());
        assert!(preset_matches_exe("r5apex.exe", true, "r5apex_dx12.exe"));
        assert!(preset_matches_exe("valorant.exe", true, "valorant-win64-shipping.exe"));
        assert!(!preset_matches_exe("r5apex.exe", true, "cs2.exe"));
        assert!(!preset_matches_exe("custom.exe", false, "other.exe"));
    }

    #[cfg(target_pointer_width = "64")]
    #[test]
    fn process_entry_layout_64bit() {
        assert_eq!(std::mem::size_of::<ProcessEntry32W>(), 568);
    }
}
