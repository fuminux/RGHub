use rghub::features::{
    brightness_get, brightness_info, brightness_set, dpi_get, dpi_list, dpi_sensor_count, dpi_set,
    format_dpi_list, onboard_mode_get, onboard_mode_name, onboard_mode_set, rate_read, rate_set,
};
use rghub::hidpp::{discover, kind_name, HidppDevice};
use rghub::lighting::{
    format_color, parse_color, resolve_zones, EffectOptions, Lighting, Mode, RgbKind,
};
use std::env;

const VERSION: &str = env!("CARGO_PKG_VERSION");

fn main() {
    rghub::winhid::init_console_utf8();
    let args: Vec<String> = env::args().skip(1).collect();
    if let Err(e) = run(args) {
        eprintln!("Ошибка: {e}");
        std::process::exit(1);
    }
}

fn run(raw: Vec<String>) -> Result<(), String> {
    if raw.is_empty() {
        print_help();
        return Ok(());
    }

    // Глобальный --dev N можно ставить в любом месте командной строки.
    let mut dev_sel: Option<usize> = None;
    let mut args: Vec<String> = Vec::new();
    let mut i = 0usize;
    while i < raw.len() {
        let a = &raw[i];
        if a == "--dev" || a == "-d" {
            let v = raw
                .get(i + 1)
                .ok_or_else(|| "после --dev нужен номер устройства (см. `rghub list`)".to_string())?;
            dev_sel = Some(
                v.parse::<usize>()
                    .map_err(|_| format!("неверный номер устройства: '{v}'"))?,
            );
            i += 2;
            continue;
        }
        if let Some(v) = a.strip_prefix("--dev=") {
            dev_sel = Some(
                v.parse::<usize>()
                    .map_err(|_| format!("неверный номер устройства: '{v}'"))?,
            );
            i += 1;
            continue;
        }
        args.push(a.clone());
        i += 1;
    }

    if args.is_empty() {
        print_help();
        return Ok(());
    }
    let cmd = args[0].to_lowercase();
    let rest = &args[1..];
    match cmd.as_str() {
        "help" | "-h" | "--help" => {
            print_help();
            Ok(())
        }
        "list" | "ls" => cmd_list(),
        "info" => cmd_info(dev_sel),
        "features" => cmd_features(dev_sel),
        "light" | "rgb" | "led" => cmd_light(dev_sel, rest),
        "dpi" => cmd_dpi(dev_sel, rest),
        "rate" | "poll" | "hz" => cmd_rate(dev_sel, rest),
        "mode" | "profile-mode" => cmd_mode(dev_sel, rest),
        "brightness" | "bright" => cmd_brightness(dev_sel, rest),
        other => Err(format!(
            "неизвестная команда '{other}'. Запустите `rghub help`."
        )),
    }
}

fn print_help() {
    println!(
        r#"rghub {VERSION} — лёгкая настройка мышей Logitech G напрямую по HID++ 2.0 (без G HUB)

Использование:
  rghub [--dev N] <команда> [параметры]
  rghub list                     показать найденные устройства HID++ 2.0
  rghub --dev 1 info             подробная информация об устройстве
  rghub --dev 1 features         все фичи устройства (для отладки/реверса)

  rghub light --list             зоны и эффекты подсветки
  rghub light --zone all --mode static --color ff00aa
  rghub light -z logo -m breathe -c 00ffff --period 2000
  rghub light -z all -m cycle --period 5000
  rghub light -z all -m wave -c ff0000 --color2 0000ff --period 3000
  rghub light -m off             выключить подсветку
  rghub light --persist ...      сохранить эффект в память устройства (если поддерживается)
  rghub light --release          вернуть подсветку прошивке (для 0x8071)

  rghub dpi                      текущее DPI и поддерживаемые значения
  rghub dpi --list               только список поддерживаемых DPI
  rghub dpi 1600                 установить DPI (можно --sensor N)

  rghub rate                     текущая частота опроса и доступные
  rghub rate 1000                установить частоту (125..8000 Гц)
                                  (на мышах с 0x8100 в onboard-режиме частота берётся из
                                   профиля, поэтому rghub переключит мышь в host-режим)
  rghub mode                     режим профилей 0x8100: onboard или host
  rghub mode onboard             вернуть onboard-режим (настройки из профиля мыши)
  rghub mode host                перейти в host-режим (настройки задаёт программа)

  rghub brightness               текущая яркость и диапазон
  rghub brightness 100           установить яркость

Опции:
  --dev N, -d N    номер устройства из `rghub list` (по умолчанию первая совместимая мышь)
  -h, --help       эта справка

Режимы подсветки: off, static, breathe, cycle, wave.
Цвета: #rrggbb, rrggbb, r,g,b или имя (red, green, blue, white, ...).
Зоны: all, primary, logo, left, right, combined, primary-1..6 или номер зоны.
"#
    );
}

fn print_light_help() {
    println!(
        r#"rghub light — подсветка (HID++ 0x8071 RGBEffects / 0x8070 ColorLEDEffects)

  --list, -l             показать зоны и эффекты, ничего не менять
  --zone, -z <зона>      all (по умолчанию), primary, logo, left, right, combined,
                         primary-1..6 или номер зоны
  --mode, -m <режим>     static (по умолчанию), breathe, cycle, wave, off
  --color, -c <цвет>     основной цвет (обязателен для static/breathe/wave)
  --color2 <цвет>        второй цвет для wave (по умолчанию = --color)
  --period <мс>          период эффекта (breathe 2000, cycle/wave 5000 по умолчанию;
                         для cycle/wave округляется до кратного шагу устройства)
  --intensity <1..100>   интенсивность (по умолчанию 100)
  --direction <0..8>     направление волны (0 — по умолчанию)
  --waveform <0..6>      форма волны дыхания (0 — по умолчанию, 1 — синус, 2 — меандр...)
  --persist              сохранить в энергонезависимую память устройства
  --release              вернуть управление подсветкой прошивке (только 0x8071)
"#
    );
}

fn display_name(dev: &HidppDevice) -> String {
    if dev.name.is_empty() {
        "<без имени>".into()
    } else {
        dev.name.clone()
    }
}

fn conn_text(dev: &HidppDevice) -> String {
    if dev.device_index == 0xFF {
        "напрямую (индекс 0xFF)".into()
    } else {
        format!("через приёмник, слот {}", dev.device_index)
    }
}

fn pick_device(devs: &mut [HidppDevice], sel: Option<usize>) -> Result<usize, String> {
    if devs.is_empty() {
        return Err(
            "устройства Logitech HID++ 2.0 не найдены. Подключите мышь/ресивер и запустите `rghub list`."
                .into(),
        );
    }
    if let Some(i) = sel {
        if i >= devs.len() {
            return Err(format!(
                "нет устройства с номером {i} (найдено: {}). Список: `rghub list`.",
                devs.len()
            ));
        }
        return Ok(i);
    }
    if let Some(i) = devs
        .iter()
        .position(|d| d.is_mouse() && d.has_config_features())
    {
        return Ok(i);
    }
    if let Some(i) = devs.iter().position(|d| d.has_config_features()) {
        return Ok(i);
    }
    if let Some(i) = devs.iter().position(|d| d.is_mouse()) {
        return Ok(i);
    }
    Ok(0)
}

fn cmd_list() -> Result<(), String> {
    let devs = discover();
    if devs.is_empty() {
        println!(
            "Устройства Logitech HID++ 2.0 не найдены.\n\
             Проверьте, что мышь подключена (кабелем или через USB-ресивер) и что она не спит."
        );
        return Ok(());
    }
    println!("Найдено устройств HID++ 2.0: {}", devs.len());
    for (i, d) in devs.iter().enumerate() {
        let mut caps: Vec<&str> = Vec::new();
        if d.dpi.is_some() {
            caps.push("DPI");
        }
        if d.rgb.is_some() {
            caps.push("свет 0x8071");
        }
        if d.color_led.is_some() {
            caps.push("свет 0x8070");
        }
        if d.brightness.is_some() {
            caps.push("яркость");
        }
        if d.rate_ext.is_some() {
            caps.push("частота 0x8061");
        } else if d.rate_basic.is_some() {
            caps.push("частота 0x8060");
        }
        let caps_text = if caps.is_empty() {
            "нет известных настроечных фич".to_string()
        } else {
            caps.join(", ")
        };
        println!(
            "[{i}] {} — {}, {}, USB {:04x}:{:04x}\n      {}",
            display_name(d),
            kind_name(d.kind),
            conn_text(d),
            d.vid,
            d.pid,
            caps_text
        );
    }
    println!("\nВыбрать устройство: rghub --dev N info");
    Ok(())
}

fn cmd_info(sel: Option<usize>) -> Result<(), String> {
    let mut devs = discover();
    let idx = pick_device(&mut devs, sel)?;
    let dev = &mut devs[idx];

    println!("Устройство [{idx}]: {}", display_name(dev));
    println!("  Тип: {} (код {})", kind_name(dev.kind), dev.kind);
    println!("  Подключение: {}", conn_text(dev));
    println!("  USB VID:PID: {:04x}:{:04x}", dev.vid, dev.pid);
    if dev.onboard_profiles.is_some() {
        match onboard_mode_get(dev) {
            Some(Ok(m)) => {
                println!("  Режим профилей (0x8100): {} (код {m})", onboard_mode_name(m));
            }
            Some(Err(e)) => println!("  Режим профилей (0x8100): ошибка чтения: {e}"),
            None => {}
        }
    }

    // DPI
    if dev.dpi.is_some() {
        match dpi_sensor_count(dev) {
            Ok(sensors) => {
                println!("  DPI (0x2201): сенсоров {sensors}");
                for s in 0..sensors.min(4) {
                    match (dpi_get(dev, s), dpi_list(dev, s)) {
                        (Ok((cur, def)), Ok(list)) => {
                            println!(
                                "    сенсор {s}: текущее {cur}{}, поддерживается: {}",
                                if def > 0 {
                                    format!(", по умолчанию {def}")
                                } else {
                                    String::new()
                                },
                                format_dpi_list(&list)
                            );
                        }
                        (Err(e), _) | (_, Err(e)) => {
                            println!("    сенсор {s}: ошибка чтения: {e}");
                        }
                    }
                }
            }
            Err(e) => println!("  DPI (0x2201): ошибка чтения: {e}"),
        }
    } else {
        println!("  DPI: не поддерживается (фича 0x2201 отсутствует)");
    }

    // Частота опроса
    match rate_read(dev) {
        Ok(Some(info)) => {
            println!(
                "  Частота опроса: {} Гц (доступно: {})",
                if info.current_hz > 0 {
                    info.current_hz.to_string()
                } else {
                    "?".into()
                },
                info.supported_text()
            );
        }
        Ok(None) => println!("  Частота опроса: не поддерживается"),
        Err(e) => println!("  Частота опроса: ошибка чтения: {e}"),
    }

    // Яркость
    match (brightness_info(dev), brightness_get(dev)) {
        (Ok(Some(range)), Ok(cur)) => {
            println!(
                "  Яркость (0x8040): {cur} из {} (мин {}, шагов {})",
                range.max, range.min, range.steps
            );
        }
        (Ok(None), _) => println!("  Яркость: не поддерживается"),
        (Err(e), _) | (_, Err(e)) => println!("  Яркость: ошибка чтения: {e}"),
    }

    // Подсветка
    match Lighting::probe(dev) {
        Ok(Some(l)) => {
            println!("  Подсветка: {} v{}", l.kind.feature_name(), l.version);
            for z in &l.zones {
                println!(
                    "    зона {} ({}): {}",
                    z.index,
                    z.location_name,
                    z.effects_summary()
                );
                if let Some(cur) = &z.current {
                    println!("      сейчас: {}", cur.describe());
                }
            }
        }
        Ok(None) => println!("  Подсветка: не поддерживается (нет 0x8071/0x8070)"),
        Err(e) => println!("  Подсветка: ошибка чтения: {e}"),
    }
    Ok(())
}

fn feature_name(id: u16) -> &'static str {
    match id {
        0x0000 => "root",
        0x0001 => "featureSet",
        0x0002 => "featureInfo",
        0x0003 => "deviceInformation / firmware",
        0x0004 => "deviceUnitId",
        0x0005 => "deviceTypeAndName",
        0x0006 => "deviceGroups",
        0x0007 => "deviceFriendlyName",
        0x1000 => "batteryStatus",
        0x1001 => "batteryVoltage",
        0x1004 => "unifiedBattery",
        0x2110 => "smartShiftWheel",
        0x2111 => "smartShiftEnhanced",
        0x2201 => "adjustableDpi",
        0x2202 => "extendedAdjustableDpi",
        0x2205 => "pointerMotionScaling",
        0x8040 => "brightnessControl",
        0x8060 => "adjustableReportRate",
        0x8061 => "extendedAdjustableReportRate",
        0x8070 => "colorLedEffects",
        0x8071 => "rgbEffects",
        0x8080 => "perKeyLighting",
        0x8081 => "perKeyLighting2",
        0x8100 => "onboardProfiles",
        0x8101 => "profileManagement",
        0x8300 => "sidetone",
        _ => "",
    }
}

fn cmd_features(sel: Option<usize>) -> Result<(), String> {
    let mut devs = discover();
    let idx = pick_device(&mut devs, sel)?;
    let dev = &mut devs[idx];
    println!("Устройство [{idx}]: {}", display_name(dev));
    let ids = dev.all_features().map_err(|e| e.to_string())?;
    for id in ids {
        let name = feature_name(id);
        if name.is_empty() {
            println!("  0x{id:04X}  ?");
        } else {
            println!("  0x{id:04X}  {name}");
        }
    }
    Ok(())
}

fn cmd_light(sel: Option<usize>, rest: &[String]) -> Result<(), String> {
    let mut list = false;
    let mut release = false;
    let mut zone_spec = "all".to_string();
    let mut mode_str = "static".to_string();
    let mut color: Option<u32> = None;
    let mut color2: Option<u32> = None;
    let mut period: Option<u16> = None;
    let mut intensity: u8 = 100;
    let mut direction: u8 = 0;
    let mut waveform: u8 = 0;
    let mut persist = false;

    let mut i = 0usize;
    while i < rest.len() {
        let a = rest[i].as_str();
        let mut value = |name: &str| -> Result<String, String> {
            i += 1;
            rest.get(i)
                .cloned()
                .ok_or_else(|| format!("параметр {name} требует значение"))
        };
        match a {
            "--list" | "-l" => list = true,
            "--persist" | "-p" => persist = true,
            "--release" => release = true,
            "--zone" | "-z" => zone_spec = value(a)?,
            "--mode" | "-m" | "--effect" => mode_str = value(a)?,
            "--color" | "-c" => color = Some(parse_color(&value(a)?)?),
            "--color2" | "--color-2" => color2 = Some(parse_color(&value(a)?)?),
            "--period" | "--speed" => {
                let v = value(a)?;
                period = Some(
                    v.parse::<u16>()
                        .map_err(|_| format!("неверный период '{v}' (ожидается 1..65535 мс)"))?,
                );
            }
            "--intensity" => {
                let v = value(a)?;
                intensity = v
                    .parse::<u8>()
                    .map_err(|_| format!("неверная интенсивность '{v}' (1..100)"))?;
                if !(1..=100).contains(&intensity) {
                    return Err(format!("интенсивность {intensity} вне диапазона 1..100"));
                }
            }
            "--direction" => {
                let v = value(a)?;
                direction = v
                    .parse::<u8>()
                    .map_err(|_| format!("неверное направление '{v}' (0..8)"))?;
                if direction > 8 {
                    return Err(format!("направление {direction} вне диапазона 0..8"));
                }
            }
            "--waveform" | "--form" => {
                let v = value(a)?;
                waveform = v
                    .parse::<u8>()
                    .map_err(|_| format!("неверная форма волны '{v}' (0..6)"))?;
                if waveform > 6 {
                    return Err(format!("форма волны {waveform} вне диапазона 0..6"));
                }
            }
            "--help" | "-h" => {
                print_light_help();
                return Ok(());
            }
            other => {
                return Err(format!(
                    "неизвестный параметр light: '{other}' (см. `rghub light --help`)"
                ))
            }
        }
        i += 1;
    }

    let mut devs = discover();
    let idx = pick_device(&mut devs, sel)?;
    let dev = &mut devs[idx];
    let lighting = Lighting::probe(dev)
        .map_err(|e| e.to_string())?
        .ok_or_else(|| {
            "устройство не поддерживает управляемую подсветку (нет фич 0x8071/0x8070)".to_string()
        })?;

    if list {
        println!(
            "Устройство [{idx}]: {} — {} v{}",
            display_name(dev),
            lighting.kind.feature_name(),
            lighting.version
        );
        for z in &lighting.zones {
            println!("  Зона {} ({}):", z.index, z.location_name);
            if let Some(cur) = &z.current {
                println!("    сейчас: {}", cur.describe());
            }
            for e in &z.effects {
                let mut extra = String::new();
                if e.period > 0 {
                    extra = if lighting.kind == RgbKind::RgbEffects {
                        format!(", период/шаг {} мс", e.period)
                    } else {
                        format!(", период по умолчанию {} мс", e.period)
                    };
                }
                println!(
                    "    индекс {}: 0x{:02X} {}{} (caps 0x{:04X})",
                    e.index,
                    e.id,
                    rghub::lighting::effect_id_name(e.id),
                    extra,
                    e.caps
                );
            }
        }
        if matches!(lighting.kind, RgbKind::ColorLed) {
            for z in &lighting.zones {
                if z.persist_caps != 0 {
                    println!(
                        "  Зона {}: поддерживает сохранение эффекта (persist caps 0x{:02X})",
                        z.index, z.persist_caps
                    );
                }
            }
        }
        return Ok(());
    }

    if release {
        if lighting.kind == RgbKind::RgbEffects {
            lighting
                .release(dev)
                .map_err(|e| format!("не удалось вернуть управление подсветкой: {e}"))?;
            println!("Управление подсветкой возвращено прошивке устройства (0x8071).");
        } else {
            println!(
                "0x8070 ColorLEDEffects не поддерживает захват/освобождение подсветки:\n\
                 эффект применяется сразу. Выключить подсветку: rghub light -m off"
            );
        }
        return Ok(());
    }

    let mode = Mode::parse(&mode_str).ok_or_else(|| {
        format!("неизвестный режим '{mode_str}' (доступно: off, static, breathe, cycle, wave)")
    })?;

    if matches!(mode, Mode::Static | Mode::Breathe | Mode::Wave) && color.is_none() {
        return Err(format!(
            "для режима '{}' нужен цвет: --color #rrggbb",
            mode.name()
        ));
    }
    let c1 = color.unwrap_or(0xFFFFFF);
    let c2 = color2.unwrap_or(c1);
    let mut period_val = period.unwrap_or_else(|| mode.default_period_ms());
    if matches!(mode, Mode::Breathe | Mode::Cycle | Mode::Wave) && period_val == 0 {
        period_val = mode.default_period_ms();
    }

    let zones = resolve_zones(&lighting, &zone_spec)?;

    if lighting.kind == RgbKind::RgbEffects {
        lighting
            .claim(dev)
            .map_err(|e| format!("не удалось забрать управление подсветкой: {e}"))?;
    }

    let opt = EffectOptions {
        color: c1,
        color2: c2,
        period: period_val,
        intensity,
        direction,
        waveform,
    };

    let all_zones = zone_spec.eq_ignore_ascii_case("all")
        || zone_spec == "*"
        || zone_spec.eq_ignore_ascii_case("все");
    let mut applied = 0usize;
    for zi in zones {
        let zone = &lighting.zones[zi];
        let zone_name = zone.location_name.clone();
        let zone_index = zone.index;
        match lighting.set_zone(dev, zi, mode, &opt, persist) {
            Ok(()) => {
                applied += 1;
                let color_note = if matches!(mode, Mode::Static | Mode::Breathe | Mode::Wave) {
                    if mode == Mode::Wave {
                        format!(" {} -> {}", format_color(c1), format_color(c2))
                    } else {
                        format!(" {}", format_color(c1))
                    }
                } else {
                    String::new()
                };
                let period_note = if matches!(mode, Mode::Breathe | Mode::Cycle | Mode::Wave) {
                    let unit = lighting.zones[zi]
                        .find_for_mode(mode)
                        .map(|e| e.period)
                        .unwrap_or(0);
                    format!(
                        ", период {} мс",
                        rghub::lighting::effective_period(mode, period_val, unit)
                    )
                } else {
                    String::new()
                };
                println!(
                    "Зона {} ({}): {}{}{} — применено{}.",
                    zone_index,
                    zone_name,
                    mode.name(),
                    color_note,
                    period_note,
                    if persist {
                        " (сохранено в память устройства)"
                    } else {
                        ""
                    }
                );
            }
            Err(e) => {
                if all_zones {
                    eprintln!("Предупреждение: зона {zone_name} пропущена: {e}");
                } else {
                    return Err(e);
                }
            }
        }
    }
    if applied == 0 {
        return Err("эффект не применился ни к одной зоне".into());
    }
    Ok(())
}

fn cmd_dpi(sel: Option<usize>, rest: &[String]) -> Result<(), String> {
    let mut list_only = false;
    let mut sensor: u8 = 0;
    let mut target: Option<u16> = None;
    let mut i = 0usize;
    while i < rest.len() {
        match rest[i].as_str() {
            "--list" | "-l" => list_only = true,
            "--sensor" | "-s" => {
                i += 1;
                let v = rest.get(i).ok_or("--sensor требует номер")?;
                sensor = v
                    .parse::<u8>()
                    .map_err(|_| format!("неверный номер сенсора: '{v}'"))?;
            }
            "--help" | "-h" => {
                println!(
                    "rghub dpi [--sensor N] [--list | <значение>]\n  \
                     без значения — показать текущее DPI и поддерживаемые;\n  \
                     --list — только список поддерживаемых DPI;\n  \
                     <значение> — установить DPI."
                );
                return Ok(());
            }
            other if other.starts_with('-') => {
                return Err(format!("неизвестный параметр dpi: '{other}'"))
            }
            other => {
                if target.is_some() {
                    return Err(format!("лишний аргумент: '{other}'"));
                }
                let v = other
                    .parse::<u16>()
                    .map_err(|_| format!("неверное значение DPI: '{other}'"))?;
                target = Some(v);
            }
        }
        i += 1;
    }

    let mut devs = discover();
    let idx = pick_device(&mut devs, sel)?;
    let dev = &mut devs[idx];
    if dev.dpi.is_none() {
        return Err("устройство не поддерживает настройку DPI (фича 0x2201 отсутствует)".into());
    }
    let sensors = dpi_sensor_count(dev).map_err(|e| e.to_string())?;
    if sensors == 0 {
        return Err("устройство сообщает 0 сенсоров DPI".into());
    }
    if sensor >= sensors {
        return Err(format!(
            "нет сенсора {sensor} (у устройства сенсоров: {sensors})"
        ));
    }

    let supported = dpi_list(dev, sensor).map_err(|e| format!("getSensorDpiList: {e}"))?;
    let (current, default) = dpi_get(dev, sensor).map_err(|e| format!("getSensorDpi: {e}"))?;

    if list_only {
        println!(
            "Сенсор {sensor}: поддерживаемые DPI: {}",
            format_dpi_list(&supported)
        );
        return Ok(());
    }

    if let Some(target) = target {
        if !supported.is_empty() && !supported.contains(&target) {
            return Err(format!(
                "DPI {target} не поддерживается устройством. Доступно: {}",
                format_dpi_list(&supported)
            ));
        }
        dpi_set(dev, sensor, target).map_err(|e| format!("setSensorDpi: {e}"))?;
        let (now, _) = dpi_get(dev, sensor).map_err(|e| format!("getSensorDpi: {e}"))?;
        if now != target {
            return Err(format!(
                "команда принята, но устройство сообщает DPI {now} вместо {target}"
            ));
        }
        println!("DPI (сенсор {sensor}): {current} -> {now}");
    } else {
        println!(
            "DPI (сенсор {sensor}): текущее {current}{}",
            if default > 0 {
                format!(", по умолчанию {default}")
            } else {
                String::new()
            }
        );
        println!("Поддерживаемые DPI: {}", format_dpi_list(&supported));
        if sensors > 1 {
            println!("У устройства {sensors} сенсора; выбор: --sensor N");
        }
    }
    Ok(())
}

fn cmd_rate(sel: Option<usize>, rest: &[String]) -> Result<(), String> {
    let mut target: Option<u32> = None;
    for a in rest {
        match a.as_str() {
            "--help" | "-h" => {
                println!(
                    "rghub rate [Гц]\n  \
                     без аргумента — показать текущую частоту опроса и доступные;\n  \
                     Гц — установить частоту (125, 250, 500, 1000, 2000, 4000, 8000)."
                );
                return Ok(());
            }
            other if other.starts_with('-') => {
                return Err(format!("неизвестный параметр rate: '{other}'"))
            }
            other => {
                if target.is_some() {
                    return Err(format!("лишний аргумент: '{other}'"));
                }
                target = Some(
                    other
                        .parse::<u32>()
                        .map_err(|_| format!("неверная частота: '{other}'"))?,
                );
            }
        }
    }

    let mut devs = discover();
    let idx = pick_device(&mut devs, sel)?;
    let dev = &mut devs[idx];

    if let Some(hz) = target {
        let outcome = rate_set(dev, hz)?;
        println!(
            "Частота опроса: {} -> {} Гц",
            if outcome.old_hz > 0 {
                outcome.old_hz.to_string()
            } else {
                "?".into()
            },
            outcome.new_hz
        );
        if outcome.host_mode_forced {
            println!(
                "Мышь переключена в host-режим (0x8100): в onboard-режиме частота опроса\n\
                 берётся из встроенного профиля и сбрасывается при возврате в него."
            );
            println!("Вернуть профиль мыши: rghub mode onboard");
        }
    } else {
        let info = rate_read(dev)
            .map_err(|e| e.to_string())?
            .ok_or_else(|| "устройство не поддерживает управление частотой опроса".to_string())?;
        println!(
            "Частота опроса: {} Гц ({})",
            if info.current_hz > 0 {
                info.current_hz.to_string()
            } else {
                "?".into()
            },
            if info.extended { "0x8061" } else { "0x8060" }
        );
        println!("Доступно: {}", info.supported_text());
    }
    if dev.onboard_profiles.is_some() {
        match onboard_mode_get(dev) {
            Some(Ok(m)) => println!("Режим профилей (0x8100): {} (код {m})", onboard_mode_name(m)),
            Some(Err(e)) => println!("Режим профилей (0x8100): ошибка чтения: {e}"),
            None => {}
        }
    }
    Ok(())
}

fn cmd_mode(sel: Option<usize>, rest: &[String]) -> Result<(), String> {
    let mut target: Option<u8> = None;
    for a in rest {
        match a.to_lowercase().as_str() {
            "--help" | "-h" => {
                println!(
                    "rghub mode [onboard|host]\n  \
                     без аргумента — показать режим профилей 0x8100;\n  \
                     onboard — настройки (DPI, частота опроса, подсветка) из встроенного профиля;\n  \
                     host — настройки задаёт компьютер/программа (нужен для смены частоты опроса)."
                );
                return Ok(());
            }
            "onboard" | "profile" | "вкл" => target = Some(0x01),
            "host" | "disable" | "выкл" => target = Some(0x02),
            other if other.starts_with('-') => {
                return Err(format!("неизвестный параметр mode: '{other}'"))
            }
            other => {
                return Err(format!(
                    "неизвестный режим '{other}' (доступно: onboard, host)"
                ))
            }
        }
    }

    let mut devs = discover();
    let idx = pick_device(&mut devs, sel)?;
    let dev = &mut devs[idx];
    if dev.onboard_profiles.is_none() {
        return Err("устройство не поддерживает режим onboard/host (нет фичи 0x8100)".into());
    }

    if let Some(mode) = target {
        let before = match onboard_mode_get(dev) {
            Some(Ok(m)) => Some(m),
            Some(Err(e)) => return Err(format!("0x8100 isOnboardMode: {e}")),
            None => None,
        };
        let now = onboard_mode_set(dev, mode)?;
        if now != mode {
            return Err(format!(
                "команда принята, но устройство сообщает режим {now} вместо {mode}"
            ));
        }
        match before {
            Some(b) if b == now => println!(
                "Режим профилей (0x8100) уже был: {} (код {now})",
                onboard_mode_name(now)
            ),
            Some(b) => println!(
                "Режим профилей (0x8100): {b} -> {now} ({})",
                onboard_mode_name(now)
            ),
            None => println!(
                "Режим профилей (0x8100): {now} ({})",
                onboard_mode_name(now)
            ),
        }
    } else {
        match onboard_mode_get(dev) {
            Some(Ok(m)) => println!("Режим профилей (0x8100): {} (код {m})", onboard_mode_name(m)),
            Some(Err(e)) => return Err(format!("0x8100 isOnboardMode: {e}")),
            None => {}
        }
    }
    Ok(())
}

fn cmd_brightness(sel: Option<usize>, rest: &[String]) -> Result<(), String> {
    let mut target: Option<u16> = None;
    for a in rest {
        match a.as_str() {
            "--help" | "-h" => {
                println!(
                    "rghub brightness [значение]\n  \
                     без аргумента — показать текущую яркость и диапазон;\n  \
                     значение — установить яркость."
                );
                return Ok(());
            }
            other if other.starts_with('-') => {
                return Err(format!("неизвестный параметр brightness: '{other}'"))
            }
            other => {
                if target.is_some() {
                    return Err(format!("лишний аргумент: '{other}'"));
                }
                target = Some(
                    other
                        .parse::<u16>()
                        .map_err(|_| format!("неверная яркость: '{other}'"))?,
                );
            }
        }
    }

    let mut devs = discover();
    let idx = pick_device(&mut devs, sel)?;
    let dev = &mut devs[idx];
    if dev.brightness.is_none() {
        return Err("устройство не поддерживает управление яркостью (фича 0x8040 отсутствует)".into());
    }
    let range = brightness_info(dev)
        .map_err(|e| e.to_string())?
        .ok_or_else(|| "устройство не поддерживает управление яркостью".to_string())?;
    let current = brightness_get(dev).map_err(|e| e.to_string())?;

    if let Some(v) = target {
        if v < range.min || v > range.max {
            return Err(format!(
                "яркость {v} вне диапазона {}..{}",
                range.min, range.max
            ));
        }
        brightness_set(dev, v).map_err(|e| e.to_string())?;
        let now = brightness_get(dev).map_err(|e| e.to_string())?;
        if now != v {
            return Err(format!(
                "команда принята, но устройство сообщает яркость {now} вместо {v}"
            ));
        }
        println!("Яркость: {current} -> {now} (диапазон {}..{})", range.min, range.max);
    } else {
        println!(
            "Яркость: {current} (диапазон {}..{}, шагов {})",
            range.min, range.max, range.steps
        );
    }
    Ok(())
}
