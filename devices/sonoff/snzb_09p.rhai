// SONOFF SNZB-09P — Siren
// Port of the zigbee-herdsman-converters definition (src/devices/sonoff.ts).
// The alert the siren reports (command 0x0f of the eWeLink cluster) arrives as a raw frame: the
// cluster has no client-side commands, as in herdsman. `alarmStatus` is read on start, join,
// announce and interview from firmware 1.1.9. `power_supply_mode` reads the battery when the
// siren is on external power (a responder), and the battery reports only 100% then.

const CLUSTER = "customClusterEwelink";

fn alarm_state(code) {
    let alarm_type = switch code { 0 => "none", 1 => "manual", 2 => "scene", _ => () };
    if alarm_type == () { return (); }
    #{ alarm_type: alarm_type, siren_on: if alarm_type == "none" { "OFF" } else { "ON" } }
}

device(#{
    zigbee_model: ["SNZB-09P"],
    model: "SNZB-09P",
    vendor: "SONOFF",
    description: "Siren",
    ota: true,
    extend: [
        custom_cluster(CLUSTER, 0xfc11, #{
            powerSupplyMode: #{ id: 0x0024, type: "enum8" },
            alarmSoundEnable: #{ id: 0x2026, type: "bool" },
            alarmLightEnable: #{ id: 0x2022, type: "bool" },
            alarmSoundType: #{ id: 0x2023, type: "enum8" },
            alarmVolumeLevel: #{ id: 0x2024, type: "enum8" },
            alarmDuration: #{ id: 0x2025, type: "uint16" },
            alarmStatus: #{ id: 0x202e, type: "uint8" },
            spilt: #{ id: 0x2000, type: "uint8" },
        }),
        // alarmStatus (0x202e) only exists from firmware 1.1.9; unknown firmware counts as unsupported
        extend(#{
            on_event: [#{
                events: ["start", "deviceJoined", "deviceAnnounce", "deviceInterview"],
                actions: [sonoff::if_firmware("1.1.9", #{ type: "higher", model_id: "SNZB-09P" }, [
                    zcl::optional(zcl::read(CLUSTER, ["alarmStatus"], #{ endpoint: 1, manufacturer_code: sonoff::MANUFACTURER_CODE })),
                ])],
            }],
        }),
        // sonoffExtend.powerSupplyModeWithChangeBatteryState()
        without_from_zigbee(enum_lookup(#{
            name: "power_supply_mode",
            lookup: [["battery", 0], ["external", 1]],
            cluster: CLUSTER,
            attribute: "powerSupplyMode",
            access: "STATE_GET",
            entity_category: "diagnostic",
            description: "Current power source of the device.",
        })),
        extend(#{
            from_zigbee: [#{ cluster: CLUSTER, types: ["attributeReport", "readResponse"],
                convert: |msg, meta| {
                    let mode = msg.data.powerSupplyMode;
                    if mode == () { return (); }
                    let mode = switch mode { 0 => "battery", 1 => "external", _ => () };
                    if mode == () { return (); }
                    let r = #{ power_supply_mode: mode };
                    if mode == "external" && meta.state.battery != 100 { r.battery = (); }
                    r
                } }],
            responders: [#{ cluster: CLUSTER, types: ["attributeReport", "readResponse"],
                respond: |msg, meta| {
                    if msg.data.powerSupplyMode == 1 {
                        [zcl::optional(zcl::read("genPowerCfg", ["batteryPercentageRemaining"]))]
                    } else { [] }
                } }],
        }),
        // sonoffExtend.batteryWithPowerSupplyMode(): m.battery() with fzLocal.snzb_09p_battery
        without_from_zigbee(battery()),
        extend(#{
            from_zigbee: [#{ cluster: "genPowerCfg", types: ["attributeReport", "readResponse"],
                convert: |msg, meta| {
                    let raw = msg.data.batteryPercentageRemaining;
                    if raw == () || raw >= 255 { return (); }
                    let battery = precision_round(raw / 2.0, 2);
                    // External power mode only accepts a 100% battery report.
                    if meta.state.power_supply_mode == "external" && battery != 100.0 { return (); }
                    #{ battery: battery }
                } }],
        }),
        binary(#{
            name: "alarm_sound_enable",
            cluster: CLUSTER,
            attribute: "alarmSoundEnable",
            entity_category: "config",
            manufacturer_code: sonoff::MANUFACTURER_CODE,
            description: "Enable or disable the alarm sound.",
            value_on: ["ON", 0x01],
            value_off: ["OFF", 0x00],
        }),
        binary(#{
            name: "alarm_light_enable",
            cluster: CLUSTER,
            attribute: "alarmLightEnable",
            entity_category: "config",
            manufacturer_code: sonoff::MANUFACTURER_CODE,
            description: "Enable or disable the alarm light.",
            value_on: ["ON", 0x01],
            value_off: ["OFF", 0x00],
        }),
        binary(#{
            name: "tamper",
            cluster: CLUSTER,
            attribute: "spilt",
            entity_category: "diagnostic",
            access: "STATE_GET",
            manufacturer_code: sonoff::MANUFACTURER_CODE,
            description: "Tamper-proof status",
            value_on: [true, 0x01],
            value_off: [false, 0x00],
        }),
        sonoff::when_firmware_values(enum_lookup(#{
            name: "alarm_sound_type",
            lookup: [
                ["siren_classic", 0x00], ["siren_steady", 0x01], ["siren_rising", 0x03],
                ["siren_warning", 0x05], ["siren_rapid", 0x06], ["siren_emergency", 0x08],
                ["tone_chirp", 0x02], ["tone_hi_lo", 0x04], ["tone_intermittent", 0x07],
                ["tone_pulse", 0x09], ["chime_doorbell", 0x0a], ["chime_classic_clock", 0x0b],
                ["chime_electronic_clock", 0x0c], ["chime_bright", 0x0d], ["chime_soft", 0x0e],
            ],
            cluster: CLUSTER,
            attribute: "alarmSoundType",
            entity_category: "config",
            description: "Select the alarm sound preset.",
        }), ["chime_doorbell", "chime_classic_clock", "chime_electronic_clock", "chime_bright", "chime_soft"],
            "1.1.9", #{ type: "higher", model_id: "SNZB-09P" }),
        enum_lookup(#{
            name: "alarm_volume_level",
            lookup: [["low", 0x00], ["medium", 0x01], ["high", 0x02], ["max", 0x03]],
            cluster: CLUSTER,
            attribute: "alarmVolumeLevel",
            entity_category: "config",
            description: "Set the alarm sound volume level.",
        }),
        numeric(#{
            name: "alarm_duration",
            cluster: CLUSTER,
            attribute: "alarmDuration",
            entity_category: "config",
            description: "Alarm duration in seconds.",
            value_min: 1,
            value_max: 900,
            unit: "s",
        }),
    ],
    from_zigbee: [
        // fzLocal.snzb_09p_alert: `data` = [4, alarm type]
        #{ cluster: CLUSTER, types: ["raw"],
           convert: |msg, meta| {
               let f = msg.data.raw;
               if f.len() < 5 || f[2] != 0x0f || f[3] != 4 { return (); }
               alarm_state(f[4])
           } },
        // fzLocal.snzb_09p_alarm_status
        #{ cluster: CLUSTER, types: ["attributeReport", "readResponse"],
           convert: |msg, meta| {
               let status = msg.data.alarmStatus;
               if status == () { return (); }
               alarm_state(status)
           } },
    ],
    to_zigbee: [
        // tzLocal.snzb_09p_alert: 0 starts the siren, 1 stops it
        #{ key: ["siren_on"],
           convert_set: |key, value, meta| #{
               actions: [zcl::command(CLUSTER, 0x0f, [if meta.message.siren_on == "ON" { 0 } else { 1 }], #{ disable_response: true, endpoint: 1 })],
               state: #{ siren_on: if value == "ON" || value == true { "ON" } else { "OFF" } },
           } },
    ],
    exposes: [
        e::binary("siren_on", access::SET, "ON", "OFF")
            .with_label("Siren on")
            .with_description("using the configured sound, light, volume, and duration."),
    ],
    configure: [
        zcl::bind(CLUSTER, #{ endpoint: 1 }),
        zcl::read(CLUSTER, ["spilt"], #{ endpoint: 1, manufacturer_code: sonoff::MANUFACTURER_CODE }),
    ],
});
