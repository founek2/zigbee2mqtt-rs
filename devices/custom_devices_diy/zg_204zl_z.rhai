// Custom devices (DiY) ZG-204ZL-z — Luminance motion sensor (pvvx/ZigbeeTLc)
// Port of the zigbee-herdsman-converters definition (src/devices/custom_devices_diy.ts, "ZG-204ZL-z").

device(#{
    zigbee_model: ["ZG-204ZL-z"],
    model: "ZG-204ZL-z",
    vendor: "Custom devices (DiY)",
    description: "Luminance motion sensor (pvvx/ZigbeeTLc)",
    ota: true,

    extend: [
        battery(),
        occupancy(),
        illuminance(),
        enum_lookup(#{ name: "power_on_behavior", cluster: "genOnOff", attribute: "startUpOnOff", lookup: [["off", 0], ["on", 1], ["toggle", 2], ["previous", 255]], description: "Power-on behavior" }),
        numeric(#{ name: "pir_timeout", cluster: "msOccupancySensing", attribute: "pirOToUDelay", unit: "s", value_min: 0, value_max: 65535, access: "ALL", description: "PIR timeout in seconds" }),
    ],
});
