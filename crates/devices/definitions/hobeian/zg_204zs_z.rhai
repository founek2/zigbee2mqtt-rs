// HOBEIAN ZG-204ZS-z — Dual PIR and mmWave radar presence and luminance sensor (pvvx/ZigbeeTLc)
// Port of the zigbee-herdsman-converters definition (src/devices/zigbeetlc.ts, "ZG-204ZS-z").

device(#{
    zigbee_model: ["ZG-204ZS-z", "ZG-204ZM-z"],
    model: "ZG-204ZS-z",
    vendor: "HOBEIAN",
    description: "Dual PIR and mmWave radar presence and luminance sensor (pvvx/ZigbeeTLc)",
    ota: true,

    extend: [
        battery(#{ voltage: true }),
        illuminance(),
        // zg204zsMotion(), its extend 2: the occupancy bits (1 occupied, 2 PIR, 4 radar)
        extend(#{
            exposes: [
                e::binary("occupancy", access::STATE_GET, true, false).with_description("Indicates whether the device detected occupancy"),
                e::binary("motion", access::STATE, true, false).with_description("Indicates whether PIR motion is detected"),
                e::binary("presence", access::STATE, true, false).with_description("Indicates whether mmWave radar presence is detected"),
                e::enum_("presence_state", access::STATE, ["clear", "motion", "presence", "motion_and_presence"]).with_description("Current presence state"),
            ],
            from_zigbee: [#{ cluster: "msOccupancySensing", types: ["attributeReport", "readResponse"],
                convert: |msg, meta| {
                    if msg.data.occupancy == () { return (); }
                    let raw = js_int(js_number(msg.data.occupancy));
                    let pir = (raw & 0x02) > 0;
                    let radar = (raw & 0x04) > 0;
                    let state = if pir && radar { "motion_and_presence" } else if pir { "motion" } else if radar { "presence" } else { "clear" };
                    #{ occupancy: (raw & 0x01) > 0, motion: pir, presence: radar, presence_state: state }
                } }],
            to_zigbee: [#{ key: ["occupancy"], convert_get: |key, meta| [zcl::read("msOccupancySensing", ["occupancy"])] }],
        }),
        on_off(#{ power_on_behavior: false, description: "Enable remote On/Off binding. ON: occupancy occupied sends action \"on\", clear sends action \"off\". OFF: no occupancy actions." }),
        enum_lookup(#{ name: "power_on_behavior", cluster: "genOnOff", attribute: "startUpOnOff", lookup: [["off", 0], ["on", 1], ["toggle", 2], ["previous", 255]], description: "Power-on behavior for state (remote On/Off enable)" }),
        numeric(#{ name: "fading_time", label: "Fading time", cluster: "msOccupancySensing", attribute: "pirOToUDelay", unit: "s", value_min: 0, value_max: 524, access: "ALL", entity_category: "config", description: "Occupancy hold time in seconds. Firmware default 35 s." }),
        numeric(#{ name: "zone1_motion_threshold", label: "Zone 1 motion threshold", cluster: "msOccupancySensing", attribute: #{ id: 20737, type: 32 }, value_min: 0, value_max: 99, access: "ALL", entity_category: "config", description: "Zone 1 (0-2m) motion sensitivity threshold (higher = less sensitive, 99 = disabled). Firmware default 14." }),
        numeric(#{ name: "zone1_still_threshold", label: "Zone 1 still threshold", cluster: "msOccupancySensing", attribute: #{ id: 20738, type: 32 }, value_min: 0, value_max: 99, access: "ALL", entity_category: "config", description: "Zone 1 (0-2m) still presence threshold (higher = less sensitive, 99 = disabled). Firmware default 2." }),
        numeric(#{ name: "zone2_motion_threshold", label: "Zone 2 motion threshold", cluster: "msOccupancySensing", attribute: #{ id: 20739, type: 32 }, value_min: 0, value_max: 99, access: "ALL", entity_category: "config", description: "Zone 2 (2-5m) motion sensitivity threshold (higher = less sensitive, 99 = disabled). Firmware default 10." }),
        numeric(#{ name: "zone2_still_threshold", label: "Zone 2 still threshold", cluster: "msOccupancySensing", attribute: #{ id: 20740, type: 32 }, value_min: 0, value_max: 99, access: "ALL", entity_category: "config", description: "Zone 2 (2-5m) still presence threshold (higher = less sensitive, 99 = disabled). Firmware default 4." }),
        numeric(#{ name: "zone3_motion_threshold", label: "Zone 3 motion threshold", cluster: "msOccupancySensing", attribute: #{ id: 20741, type: 32 }, value_min: 0, value_max: 99, access: "ALL", entity_category: "config", description: "Zone 3 (5-10m) motion sensitivity threshold (higher = less sensitive, 99 = disabled). Firmware default 10." }),
        numeric(#{ name: "zone3_still_threshold", label: "Zone 3 still threshold", cluster: "msOccupancySensing", attribute: #{ id: 20742, type: 32 }, value_min: 0, value_max: 99, access: "ALL", entity_category: "config", description: "Zone 3 (5-10m) still presence threshold (higher = less sensitive, 99 = disabled). Firmware default 4." }),
        numeric(#{ name: "radar_trigger_scans", label: "Radar trigger scans", cluster: "msOccupancySensing", attribute: #{ id: 20743, type: 32 }, value_min: 1, value_max: 10, access: "ALL", entity_category: "config", description: "Number of consecutive radar scans needed to trigger presence (1 = instant). Firmware default 1." }),
        commands_on_off(),
    ],
});
