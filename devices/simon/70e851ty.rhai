// SIMON 70E851TY — i7 2-gang smart switch (no neutral)
// Port of the zigbee-herdsman-converters definition (src/devices/simon.ts, "70E851TY").

device(#{
    zigbee_model: ["70E851TY"],
    fingerprint: [
        #{ manufacturer_name: "_TZ2000_zzk5p7jx29mq7nym" },
    ],
    model: "70E851TY",
    vendor: "SIMON",
    description: "i7 2-gang smart switch (no neutral)",
    multi_endpoint: true,

    extend: [
        device_endpoints(#{ endpoints: [["left", 1], ["right", 2]] }),
        on_off(#{ power_on_behavior: false, endpoint_names: ["left", "right"], configure_reporting: false }),
        tuya::led_indicator(),
    ],
});
