// Tuya TS011F_quad_power1 — Switch with 4 gangs
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "TS011F_quad_power1").

device(#{
    fingerprint: [
        #{ model_id: "TS011F", manufacturer_name: "_TZ3000_qiutut5y" },
    ],
    model: "TS011F_quad_power1",
    vendor: "Tuya",
    description: "Switch with 4 gangs",

    extend: [
        device_endpoints(#{ endpoints: [["1", 1], ["2", 2], ["3", 3], ["4", 4]] }),
        on_off(#{ power_on_behavior: false, endpoint_names: ["1", "2", "3", "4"] }),
    ],
});
