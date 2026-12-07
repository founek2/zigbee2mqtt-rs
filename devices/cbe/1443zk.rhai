// CBE 1443ZK — Thermostatic radiator valve
// Port of the zigbee-herdsman-converters definition (src/devices/avatto.ts, "1443ZK").

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE284_16m4bgsv" },
    ],
    model: "1443ZK",
    vendor: "CBE",
    description: "Thermostatic radiator valve",

    exposes: [
        e::battery(),
        e::child_lock(),
        e::climate().with_preset(["manual", "schedule", "eco", "comfort", "antifrost", "off"], "Mode of this device (similar to system_mode)").with_local_temperature(access::STATE, "Current temperature measured on the device").with_setpoint("current_heating_setpoint", 5, 35, 0.5, access::STATE_SET).with_running_state(["idle", "heat"], access::STATE, "The current running state"),
    ],

    extend: [
        tuya::base(#{ time_start: "2000", force_time_updates: true }),
        tuya::datapoints([
            [2, "preset", #{ lookup: #{ "manual": tuya::enum_(0), "schedule": tuya::enum_(1), "eco": tuya::enum_(2), "comfort": tuya::enum_(3), "antifrost": tuya::enum_(4), "off": tuya::enum_(5) } }],
            [3, "running_state", #{ lookup: #{ "idle": 1, "heat": 0 } }],
            [4, "current_heating_setpoint", #{ from: |v, meta| if v == -1 || v == 0xffffffff { () } else { v / 10.0 }, to: |v, meta| math_round(v * 10.0) }],
            [5, "local_temperature", "divideBy10"],
            [6, "battery", "raw"],
            [7, "child_lock", "lockUnlock"],
        ]),
    ],
});
