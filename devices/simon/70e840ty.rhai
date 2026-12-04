// SIMON 70E840TY — i7 3-gang smart switch (neutral)
// Port of the zigbee-herdsman-converters definition (src/devices/simon.ts, "70E840TY").

device(#{
    zigbee_model: ["70E840TY"],
    fingerprint: [
        #{ manufacturer_name: "_TZ2000_8auyu8pgbug5fzl5" },
    ],
    model: "70E840TY",
    vendor: "SIMON",
    description: "i7 3-gang smart switch (neutral)",
    multi_endpoint: true,

    extend: [
        device_endpoints(#{ endpoints: [["left", 1], ["middle", 2], ["right", 3]] }),
        on_off(#{ power_on_behavior: false, endpoint_names: ["left", "middle", "right"] }),
        tuya::led_indicator(),
    ],
});
