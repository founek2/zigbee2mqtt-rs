// Sengled E13-A21 — Flood light with motion sensor light outdoor
// Port of the zigbee-herdsman-converters definition (src/devices/sengled.ts, "E13-A21").

device(#{
    zigbee_model: ["E13-A21"],
    model: "E13-A21",
    vendor: "Sengled",
    description: "Flood light with motion sensor light outdoor",
    ota: true,

    extend: [
        identify(),
        light(#{ effect: false, power_on_behavior: false, color: false }),
        electricity_meter(#{ cluster: "metering", power: #{ min: 5 }, energy: #{ min: 5 } }),
        custom_cluster("manuSpecificSengledMotionSensor", 64513, #{ "triggerCondition": #{ id: 0, type: 32, manufacturer_code: 4448 }, "enableAutoOnOff": #{ id: 1, type: 16, manufacturer_code: 4448 }, "motionStatus": #{ id: 3, type: 32, manufacturer_code: 4448 }, "offDelay": #{ id: 4, type: 33, manufacturer_code: 4448 } }, #{ manufacturer_code: 4448 }),
        enum_lookup(#{ name: "trigger_condition", lookup: [["dark", 0], ["weak_light", 1]], cluster: "manuSpecificSengledMotionSensor", attribute: "triggerCondition", description: "Choose whether the PAR38 bulb comes on when motion is detected under weak light conditions or dark conditions", manufacturer_code: 4448, access: "STATE_SET" }),
        binary(#{ name: "enable_auto_on_off", cluster: "manuSpecificSengledMotionSensor", attribute: "enableAutoOnOff", description: "Enable the PAR38 bulb to turn on automatically when motion is detected", value_on: [true, 1], value_off: [false, 0], manufacturer_code: 4448, access: "STATE_SET" }),
        binary(#{ name: "motion_status", cluster: "manuSpecificSengledMotionSensor", attribute: "motionStatus", reporting: #{ min: "1_SECOND", max: "MAX", change: 1 }, description: "Whether the PAR38 bulb has detected motion", value_on: [true, 1], value_off: [false, 0], manufacturer_code: 4448, access: "STATE_GET" }),
        numeric(#{ name: "off_delay", cluster: "manuSpecificSengledMotionSensor", attribute: "offDelay", description: "How long the light stays on once the motion sensor is triggered", value_min: 30, value_max: 14400, value_step: 1, unit: "seconds", manufacturer_code: 4448, access: "STATE_SET" }),
    ],
});
