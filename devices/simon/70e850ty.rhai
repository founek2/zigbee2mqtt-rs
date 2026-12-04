// SIMON 70E850TY — i7 1-gang smart switch (no neutral)
// Port of the zigbee-herdsman-converters definition (src/devices/simon.ts, "70E850TY").

device(#{
    zigbee_model: ["70E850TY"],
    fingerprint: [
        #{ manufacturer_name: "_TZ2000_s93al43ewlu7wzwi" },
    ],
    model: "70E850TY",
    vendor: "SIMON",
    description: "i7 1-gang smart switch (no neutral)",
    multi_endpoint: true,

    extend: [
        device_endpoints(#{ endpoints: [["switch", 1]] }),
        on_off(#{ power_on_behavior: false, endpoint_names: ["switch"], configure_reporting: false }),
        tuya::led_indicator(),
    ],
});
