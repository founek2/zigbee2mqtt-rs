// easyiot ZB-PM01 — Smart circuit breaker with Metering
// Port of the zigbee-herdsman-converters definition (src/devices/easyiot.ts, "ZB-PM01").

device(#{
    zigbee_model: ["ZB-PM01"],
    model: "ZB-PM01",
    vendor: "easyiot",
    description: "Smart circuit breaker with Metering",

    extend: [
        on_off(#{ power_on_behavior: false }),
        electricity_meter(),
    ],
});
