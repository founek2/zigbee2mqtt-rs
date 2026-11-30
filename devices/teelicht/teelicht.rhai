// teelicht teelicht — Rechargeable tealight that flickers like a real candle
// Port of the zigbee-herdsman-converters definition (src/devices/teelicht.ts, "teelicht").

device(#{
    zigbee_model: ["teelicht-c6"],
    model: "teelicht",
    vendor: "teelicht",
    description: "Rechargeable tealight that flickers like a real candle",

    extend: [
        custom_cluster("teelichtFlicker", 64512, #{ "flickerDepth": #{ id: 0, type: 32 }, "flickerSpeed": #{ id: 1, type: 32 }, "flickerEffect": #{ id: 2, type: 48 }, "powerState": #{ id: 3, type: 48 } }),
        light(#{ color_temp: #{ range: [370, 555], startup: false }, power_on_behavior: false, effect: false, configure_reporting: true }),
        identify(),
        enum_lookup(#{ name: "power_state", cluster: "teelichtFlicker", attribute: "powerState", description: "On battery, charging over USB, charged, or on USB without a cell.", lookup: [["battery", 0], ["charging", 1], ["charged", 2], ["no_cell", 3]], access: "STATE_GET", reporting: #{ min: 0, max: 3600, change: 0 }, entity_category: "diagnostic" }),
        battery(#{ voltage: true, voltage_reporting: true, percentage_reporting_config: #{ min: 10, max: 3600, change: 2 }, voltage_reporting_config: #{ min: 10, max: 3600, change: 1 } }),
        numeric(#{ name: "flicker_depth", cluster: "teelichtFlicker", attribute: "flickerDepth", description: "How strongly the flame flickers. 0 is a steady light.", unit: "%", value_min: 0, value_max: 100, value_step: 1, access: "ALL", reporting: false, entity_category: "config" }),
        numeric(#{ name: "flicker_speed", cluster: "teelichtFlicker", attribute: "flickerSpeed", description: "Speed of the flicker, 1 is a calm candle.", unit: "x", value_min: 0.3, value_max: 4, value_step: 0.1, scale: 10, precision: 1, access: "ALL", reporting: false, entity_category: "config" }),
        enum_lookup(#{ name: "flicker_effect", cluster: "teelichtFlicker", attribute: "flickerEffect", description: "Candle flicker or a steady light.", lookup: [["candle", 0], ["steady", 1]], access: "ALL", reporting: false, entity_category: "config" }),
    ],
});
