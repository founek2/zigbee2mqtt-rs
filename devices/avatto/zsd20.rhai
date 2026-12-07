// AVATTO ZSD20 — Smart smoke alarm
// Port of the zigbee-herdsman-converters definition (src/devices/avatto.ts, "ZSD20").

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE284_uqzwwjas" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE284_zeeqkb0p" },
    ],
    model: "ZSD20",
    vendor: "AVATTO",
    description: "Smart smoke alarm",

    exposes: [
        e::enum_("smoke_sensor_state", access::STATE, ["alarm", "normal"]).with_description("Smoke sensor state"),
        e::binary("self_checking", access::STATE_SET, "ON", "OFF"),
        e::text("fault", access::STATE).with_description("Fault status"),
        e::battery(),
        e::binary("muffling", access::STATE_SET, "ON", "OFF"),
    ],

    extend: [
        tuya::base(#{ force_time_updates: true }),
        tuya::datapoints([
            [1, "smoke_sensor_state", #{ lookup: #{ "alarm": tuya::enum_(0), "normal": tuya::enum_(1) } }],
            [8, "self_checking", "onOff"],
            [11, "fault", #{ from: |v, meta| {
                if v == 0 { return "No faults"; }
                let names = ["serious fault", "sensor fault", "probe fault", "power fault"];
                let faults = "";
                for i in 0..names.len() {
                    if (v & (1 << i)) != 0 { faults += if faults == "" { names[i] } else { ", " + names[i] }; }
                }
                faults
            } }],
            [15, "battery", "raw"],
            [16, "muffling", "onOff"],
        ]),
    ],
});
