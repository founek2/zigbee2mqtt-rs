// SIMON 70E852TY — i7 3-gang smart switch (no neutral)
// Port of the zigbee-herdsman-converters definition (src/devices/simon.ts, "70E852TY").

device(#{
    zigbee_model: ["70E852TY"],
    fingerprint: [
        #{ manufacturer_name: "_TZ2000_p4vghfngci5te7ol" },
    ],
    model: "70E852TY",
    vendor: "SIMON",
    description: "i7 3-gang smart switch (no neutral)",
    multi_endpoint: true,

    extend: [
        device_endpoints(#{ endpoints: [["left", 1], ["middle", 2], ["right", 3]] }),
        on_off(#{ power_on_behavior: false, endpoint_names: ["left", "middle", "right"], configure_reporting: false }),
        tuya::led_indicator(),
    ],
});
