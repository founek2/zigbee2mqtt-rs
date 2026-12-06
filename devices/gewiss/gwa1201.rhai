// Gewiss GWA1201 — Chorus on/off switch
// Port of the zigbee-herdsman-converters definition (src/devices/gewiss.ts, "GWA1201").

device(#{
    zigbee_model: ["GWA1201_TWO_WAY_SWITCH"],
    model: "GWA1201",
    vendor: "Gewiss",
    description: "Chorus on/off switch",
    ota: true,

    extend: [
        on_off(#{ power_on_behavior: true }),
        identify(),
        custom_cluster("gewissLed", 64889, #{ "ledStandby": #{ id: 1, type: 32, manufacturer_code: 6548 } }, #{ manufacturer_code: 6548 }),
        numeric(#{ name: "led_standby_brightness", cluster: "gewissLed", attribute: #{ id: 1, type: 32 }, description: "LED standby brightness", value_min: 0, value_max: 100, value_step: 1, unit: "%", scale: 2.55, access: "ALL", manufacturer_code: 6548 }),
    ],
});
