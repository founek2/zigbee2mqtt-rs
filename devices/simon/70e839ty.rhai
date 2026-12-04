// SIMON 70E839TY — i7 2-gang smart switch (neutral)
// Port of the zigbee-herdsman-converters definition (src/devices/simon.ts, "70E839TY").

device(#{
    zigbee_model: ["70E839TY"],
    fingerprint: [
        #{ manufacturer_name: "_TZ2000_vvxwtxzf96vvarzj" },
        #{ manufacturer_name: "_TZ2000_mqovtiqe8m6av6po" },
    ],
    model: "70E839TY",
    vendor: "SIMON",
    description: "i7 2-gang smart switch (neutral)",
    multi_endpoint: true,

    extend: [
        device_endpoints(#{ endpoints: [["left", 1], ["right", 2]] }),
        on_off(#{ power_on_behavior: false, endpoint_names: ["left", "right"] }),
        tuya::led_indicator(),
    ],
});
