// Tuya TS202PIR1-z — ZP01 PIR motion sensor (pvvx/ZigbeeTLc)
// Port of the zigbee-herdsman-converters definition (src/devices/zigbeetlc.ts, "TS202PIR1-z").

device(#{
    zigbee_model: ["TS202PIR1-z"],
    model: "TS202PIR1-z",
    vendor: "Tuya",
    description: "ZP01 PIR motion sensor (pvvx/ZigbeeTLc)",
    ota: true,

    extend: [
        battery(#{ voltage: true }),
        occupancy(),
        on_off(#{ power_on_behavior: false, description: "Enable remote On/Off binding. ON: occupancy occupied sends action \"on\", clear sends action \"off\". OFF: no occupancy actions." }),
        enum_lookup(#{ name: "power_on_behavior", cluster: "genOnOff", attribute: "startUpOnOff", lookup: [["off", 0], ["on", 1], ["toggle", 2], ["previous", 255]], description: "Power-on behavior for state (remote On/Off enable)" }),
        numeric(#{ name: "pir_timeout", cluster: "msOccupancySensing", attribute: "pirOToUDelay", unit: "s", value_min: 0, value_max: 65535, access: "ALL", description: "PIR occupancy timeout in seconds (firmware default ~35s; board R5/R6 may limit minimum)" }),
        commands_on_off(),
    ],
});
