// DAEWOO WKE502Z — Smart Zigbee keypad with RFID badge reader
// Port of the zigbee-herdsman-converters definition (src/devices/daewoo.ts, "WKE502Z").
// dp 101 ("hub mode") must be written true after every power cycle for arm_away (dp 27) and
// arm_home (dp 28) to reach Zigbee; the keypad repeats those until the hub acknowledges them with
// dp 23 = true. dps 104 to 107 and 110 are volatile, so they are restored from the state when the
// device announces itself.

const VOLATILE_DPS = [[104, "beep_sound_enabled"], [105, "quick_home_enabled"], [106, "quick_disarm_enabled"],
                      [107, "quick_arm_enabled"], [110, "quick_sos_enabled"]];

// `tuya.valueConverter.onOff.from`
fn on_off_from(v) {
    if v == true { "ON" } else if v == false { "OFF" } else { throw `Value '${js_string(v)}' is not allowed, expected one of true,false`; }
}

// `localISOString`: the local time with its milliseconds and offset (`2026-12-15T09:30:00.250+01:00`)
fn local_iso_string() {
    let now = date_now();
    let text = date_local_iso(now);
    let ms = `${now % 1000}`;
    while ms.len() < 3 { ms = "0" + ms; }
    text.sub_string(0, 19) + "." + ms + text.sub_string(19)
}

fn hub_mode() { tuya::send_dp(101, tuya::DP_BOOL, true, #{ seq: 1 }) }

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_rt5dklro" },
    ],
    model: "WKE502Z",
    vendor: "DAEWOO",
    description: "Smart Zigbee keypad with RFID badge reader",

    exposes: [
        e::action(["disarm", "arm_away", "arm_home", "sos"]),
        e::numeric("arm_mode", access::STATE).with_description("Arm mode reported at startup only: 0=disarmed, 2=armed. NOT updated in real-time."),
        e::binary("armed", access::STATE_SET, true, false).with_description("Arm state — write true to manually confirm arm_away/arm_home to the keypad"),
        e::binary("sos_alarm", access::STATE, true, false).with_description("SOS alarm active — set true by SOS keypress, cleared false by disarm"),
        e::battery(),
        e::tamper(),
        e::text("user_id", access::STATE).with_description("User ID (RFID badge slot or PIN index) that triggered the last action"),
        e::text("user_last_seen", access::STATE).with_description("ISO timestamp of last user authentication — updates on every badge/code event"),
        e::text("last_added_user_code", access::STATE).with_description("Last code entered by a user"),
        e::text("admin_code", access::STATE_SET).with_description("Admin code (change with caution)"),
        e::numeric("arm_delay_time", access::STATE_SET).with_unit("s").with_description("Delay before arming (0-180 s)").with_value_min(0).with_value_max(180),
        e::binary("beep_sound_enabled", access::STATE_SET, "ON", "OFF").with_description("Enable keypad beep on key press"),
        e::binary("arm_delay_beep_sound", access::STATE_SET, "ON", "OFF").with_description("Beep during arm delay countdown"),
        e::binary("quick_home_enabled", access::STATE_SET, "ON", "OFF").with_description("Allow arm-home without entering a code"),
        e::binary("quick_arm_enabled", access::STATE_SET, "ON", "OFF").with_description("Allow arm-away without entering a code"),
        e::binary("quick_disarm_enabled", access::STATE_SET, "ON", "OFF").with_description("Allow disarm without entering a code"),
        e::binary("quick_sos_enabled", access::STATE_SET, "ON", "OFF").with_description("Allow SOS without entering a code"),
    ],

    // `fzAck`: acknowledge arm_away / arm_home so that the keypad stops repeating them
    responders: [#{
        cluster: "manuSpecificTuya",
        types: ["commandDataResponse", "commandDataReport", "commandActiveStatusReport", "commandActiveStatusReportAlt"],
        respond: |msg, meta| {
            for entry in msg.data.dpValues {
                if entry.dp == 27 || entry.dp == 28 { return [tuya::send_dp(23, tuya::DP_BOOL, true, #{ seq: 1 })]; }
            }
            []
        },
    }],

    extend: [
        tuya::base(),
        tuya::datapoints([
            [23, (), #{ from: |v, meta| #{ armed: v == true || v == 1 } }],
            [23, "armed", #{ to: |v, meta| if js_truthy(v) { 1 } else { 0 } }],
            [3, "battery", "raw"],
            [24, "tamper", #{ from: |v, meta| v == true || v == 1, to: |v, meta| if js_truthy(v) { 1 } else { 0 } }],
            [25, "arm_mode", "raw"],
            // the actions carry user_last_seen: dp 112 doesn't always come with arm_away / arm_home
            [26, (), #{ from: |v, meta| #{ action: "disarm", sos_alarm: false, user_last_seen: local_iso_string() } }],
            [27, (), #{ from: |v, meta| #{ action: "arm_away", armed: true, user_last_seen: local_iso_string() } }],
            [28, (), #{ from: |v, meta| #{ action: "arm_home", armed: true, user_last_seen: local_iso_string() } }],
            [29, (), #{ from: |v, meta| #{ action: "sos", sos_alarm: true, user_last_seen: local_iso_string() } }],
            [103, "arm_delay_time", "raw"],
            [104, "beep_sound_enabled", "onOff"],
            [105, "quick_home_enabled", #{ from: |v, meta| on_off_from(v), to: |v, meta| v == "ON" }],
            [106, "quick_disarm_enabled", "onOff"],
            [107, "quick_arm_enabled", "onOff"],
            [108, "admin_code", "raw"],
            [109, "last_added_user_code", "raw"],
            [110, "quick_sos_enabled", #{ from: |v, meta| on_off_from(v), to: |v, meta| v == "ON" }],
            [111, "arm_delay_beep_sound", "onOff"],
            [112, (), #{ from: |v, meta| #{ user_id: js_string(v), user_last_seen: local_iso_string() } }],
            // the hub mode's echo
            [101, (), #{ from: |v, meta| () }],
        ]),
    ],

    configure: [
        zcl::optional(zcl::read("genBasic", ["manufacturerName", "zclVersion", "appVersion", "modelId", "powerSource", 0xfffe])),
        hub_mode(),
    ],

    on_event: [#{
        events: ["deviceAnnounce"],
        actions: |event, meta| {
            let steps = [hub_mode()];
            let s = meta.state ?? #{};
            for entry in global::VOLATILE_DPS {
                let v = s[entry[1]];
                if v != () { steps += tuya::send_dp(entry[0], tuya::DP_BOOL, v == "ON" || v == true, #{ seq: 1 }); }
            }
            // herdsman's handler stops at its first failure
            [zcl::attempt(steps, [zcl::rethrow()])]
        },
    }],
});
