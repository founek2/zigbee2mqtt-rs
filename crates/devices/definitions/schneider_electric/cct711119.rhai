// Schneider Electric CCT711119 — Wiser smart plug
// Port of the zigbee-herdsman-converters definition (src/devices/schneider_electric.ts, "CCT711119").

device(#{
    zigbee_model: ["SMARTPLUG/1"],
    model: "CCT711119",
    vendor: "Schneider Electric",
    description: "Wiser smart plug",
    version: "0.0.1",

    extend: [
        on_off(),
        electricity_meter(#{ power: #{ min: 5, change: 1 }, energy: #{ min: "1_MINUTE", change: 1 }, voltage: false, current: false }),
    ],
});
