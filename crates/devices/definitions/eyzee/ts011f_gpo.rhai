// EyZEE TS011F-GPO — Zigbee double power outlet
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "TS011F-GPO").

device(#{
    fingerprint: [
        #{ model_id: "TS011F", manufacturer_name: "_TZ3000_6ycqll7a" },
    ],
    model: "TS011F-GPO",
    vendor: "EyZEE",
    description: "Zigbee double power outlet",
    endpoints: #{ right: 1, left: 2 },
    multi_endpoint: true,

    extend: [
        tuya::on_off(#{ endpoints: ["left", "right"], power_outage_memory: true, indicator_mode: true, child_lock: true }),
        without_to_zigbee(tuya::datapoints([
            [1, "state_left", "onOff"],
            [2, "state_right", "onOff"],
        ])),
    ],

    configure: [
        tuya::configure_magic_packet(),
    ],
});
