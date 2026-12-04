// SIMON 70E838TY — i7 1-gang smart switch (neutral)
// Port of the zigbee-herdsman-converters definition (src/devices/simon.ts, "70E838TY").

device(#{
    zigbee_model: ["70E838TY"],
    model: "70E838TY",
    vendor: "SIMON",
    description: "i7 1-gang smart switch (neutral)",
    multi_endpoint: true,

    extend: [
        device_endpoints(#{ endpoints: [["switch", 1]] }),
        on_off(#{ power_on_behavior: false, endpoint_names: ["switch"] }),
        tuya::led_indicator(),
    ],
});
