// Fontastic _TYST11_yfmeg60f — Thermostat radiator valve
// Port of the zigbee-herdsman-converters definition (src/devices/fontastic.ts, "_TYST11_yfmeg60f").

fn two_digits(n) {
    if n < 10 { `0${n}` } else { `${n}` }
}

// `scheduleDay.from`: the count of transitions, then per transition the minutes after midnight
// and the temperature in tenths of a degree (big endian)
fn schedule_day() {
    #{ from: |v, meta| {
        let text = "";
        let i = 1;
        while i < 1 + v[0] * 4 {
            let minutes = (v[i] << 8) | v[i + 1];
            let temperature = to_fixed(((v[i + 2] << 8) | v[i + 3]) / 10.0, 1);
            if text != "" { text += " "; }
            text += `${two_digits(minutes / 60)}:${two_digits(minutes % 60)}/${temperature}`;
            i += 4;
        }
        text
    } }
}

device(#{
    fingerprint: [
        #{ model_id: "fmeg60f\u0000", manufacturer_name: "_TYST11_yfmeg60f" },
    ],
    model: "_TYST11_yfmeg60f",
    vendor: "Fontastic",
    description: "Thermostat radiator valve",

    exposes: [
        e::battery_low(),
        e::binary("anti_scaling", access::STATE_SET, "ON", "OFF").with_description("Enables/disables bi-weekly anti-scaling feature").with_category("config"),
        e::child_lock(),
        e::away_mode().with_description("Temperature drops to 16 °C when activated and restores when off"),
        e::binary("schedule_mode", access::STATE_SET, true, false).with_description("Enable/disable the heating schedule"),
        e::binary("window_detection", access::STATE_SET, "ON", "OFF").with_description("Enables/disables window detection").with_category("config"),
        e::climate().with_local_temperature_calibration(-6, 6, 1, access::STATE_SET).with_local_temperature(access::STATE, "Current temperature measured on the device").with_setpoint("current_heating_setpoint", 5, 30, 0.5, access::STATE_SET).with_system_mode(["off", "heat"], access::STATE_SET, "Mode of this device"),
        e::binary("frost_protection", access::STATE_SET, "ON", "OFF").with_description("When Anti-Freezing function is activated, the temperature in the house is kept at 8 °C.When anti-freezing is active, the temperature is kept at 8 °C and the display shows \"AF\". Press the pair button to cancel."),
        tuya::exposes::schedule_all_days(access::STATE, "00:00/20.0 08:00/16.0 18:00/20.0 22:00/16.0"),
    ],

    extend: [
        tuya::base(#{ bind_basic_on_configure: true, time_start: "2000" }),
        tuya::datapoints([
            [8, "window_detection", "onOff"],
            [10, "frost_protection", "onOff"],
            [27, "local_temperature_calibration", "raw"],
            [40, "child_lock", "lockUnlock"],
            [101, "system_mode", #{ lookup: #{ "heat": true, "off": false } }],
            [102, "local_temperature", "divideBy10"],
            [103, "current_heating_setpoint", "divideBy10"],
            // bitmap; bit 0 is assumed to be the low battery
            [105, "battery_low", #{ from: |v, meta| (v & 1) == 1 }],
            [106, "away_mode", "raw"],
            [108, "schedule_mode", "raw"],
            [123, "schedule_monday", schedule_day()],
            [124, "schedule_tuesday", schedule_day()],
            [125, "schedule_wednesday", schedule_day()],
            [126, "schedule_thursday", schedule_day()],
            [127, "schedule_friday", schedule_day()],
            [128, "schedule_saturday", schedule_day()],
            [129, "schedule_sunday", schedule_day()],
            [130, "anti_scaling", "onOff"],
        ]),
    ],
});
