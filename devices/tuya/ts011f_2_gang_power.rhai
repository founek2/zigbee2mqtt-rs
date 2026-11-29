// Tuya TS011F_2_gang_power — 2 gang socket with power monitoring and USB
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "TS011F_2_gang_power").

device(#{
    fingerprint: [
        #{ model_id: "TS011F", manufacturer_name: "_TZ3000_bep7ccew" },
    ],
    model: "TS011F_2_gang_power",
    vendor: "Tuya",
    description: "2 gang socket with power monitoring and USB",

    extend: [
        tuya::magic_packet(),
        device_endpoints(#{ endpoints: [["left", 1], ["right", 2]], multi_endpoint_skip: ["current", "voltage", "power", "energy"] }),
        on_off(#{ power_on_behavior: false, endpoint_names: ["left", "right"] }),
        identify(),
        electricity_meter(),
    ],
});
