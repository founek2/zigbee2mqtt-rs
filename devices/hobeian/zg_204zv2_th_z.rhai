// HOBEIAN ZG-204ZV2-TH-z — Millimeter wave motion sensor v2 with temperature and humidity (pvvx/ZigbeeTLc)
// Port of the zigbee-herdsman-converters definition (src/devices/zigbeetlc.ts, "ZG-204ZV2-TH-z").

device(#{
    zigbee_model: ["ZG-204ZV2-TH-z"],
    model: "ZG-204ZV2-TH-z",
    vendor: "HOBEIAN",
    description: "Millimeter wave motion sensor v2 with temperature and humidity (pvvx/ZigbeeTLc)",
    ota: true,

    extend: [
        battery(#{ voltage: true }),
        illuminance(),
        occupancy(),
        on_off(#{ power_on_behavior: false, description: "Enable remote On/Off binding. ON: occupancy occupied sends action \"on\", clear sends action \"off\". OFF: no occupancy actions." }),
        enum_lookup(#{ name: "power_on_behavior", cluster: "genOnOff", attribute: "startUpOnOff", lookup: [["off", 0], ["on", 1], ["toggle", 2], ["previous", 255]], description: "Power-on behavior for state (remote On/Off enable)" }),
        numeric(#{ name: "fading_time", label: "Fading time", cluster: "msOccupancySensing", attribute: "pirOToUDelay", unit: "s", value_min: 0, value_max: 524, access: "ALL", entity_category: "config", description: "Occupancy hold time in seconds. Firmware default 35 s. 0 is valid and selects a hardware hold of about 2 s. Values above 524 s are clipped to 524 by the firmware." }),
        numeric(#{ name: "motion_detection_sensitivity", label: "Motion detection sensitivity", cluster: "msOccupancySensing", attribute: "pirUToOThreshold", value_min: 1, value_max: 254, access: "ALL", entity_category: "config", description: "Motion sensitivity. A lower value is more sensitive. A higher value needs a stronger or closer signal. Firmware default 125." }),
        commands_on_off(),
        temperature(#{ reporting: #{ min: "10_SECONDS", max: "1_HOUR", change: 10 } }),
        humidity(),
    ],
});
