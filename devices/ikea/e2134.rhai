// IKEA E2134 — VALLHORN wireless motion sensor
// Port of the zigbee-herdsman-converters definition (src/devices/ikea.ts, "E2134").

device(#{
    zigbee_model: ["VALLHORN Wireless Motion Sensor"],
    model: "E2134",
    vendor: "IKEA",
    description: "VALLHORN wireless motion sensor",
    ota: true,

    extend: [
        custom_cluster("manuSpecificIkeaUnknown", 64636, #{  }, #{ manufacturer_code: 4476 }),
        custom_cluster("manuSpecificIkeaMotionSensor", 64641, #{ "onOnlyWhenDark": #{ id: 0, type: 16 }, "onTime": #{ id: 2, type: 33 } }, #{ manufacturer_code: 4476 }),
        occupancy(),
        illuminance(),
        identify(#{ is_sleepy: true }),
        battery(#{ voltage: true, voltage_reporting: true }),
        without_from_zigbee(enum_lookup(#{ name: "lux_value", lookup: [["always", false], ["only_when_dark", true]], cluster: "manuSpecificIkeaMotionSensor", attribute: "onOnlyWhenDark", description: "Controls whether the motion sensor triggers at all times or only when illuminance is low.", reporting: #{ min: 0, max: 3600, change: 1 }, label: "Illuminance sensor threshold" })),
        extend(#{ from_zigbee: [#{ cluster: "manuSpecificIkeaMotionSensor", types: ["attributeReport", "readResponse"], convert: |msg, meta| #{ lux_value: if js_truthy(msg.data.onOnlyWhenDark) { "only_when_dark" } else { "always" } } }] }),
        numeric(#{ name: "timer", cluster: "manuSpecificIkeaMotionSensor", attribute: "onTime", description: "How long bound devices remain on after motion is detected.", unit: "s", reporting: #{ min: 0, max: 3600, change: 1 }, value_min: 10, value_max: 65534, value_step: 10, label: "On duration" }),
    ],
});
