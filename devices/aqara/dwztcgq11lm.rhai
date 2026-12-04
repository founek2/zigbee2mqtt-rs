// Aqara DWZTCGQ11LM — Multi-state sensor P100
// Port of the zigbee-herdsman-converters definition (src/devices/lumi.ts, "lumi.vibration.agl002").

fn setting(kind, name, id, type_, extra) {
    let m = #{
        name: name,
        cluster: "manuSpecificLumi",
        attribute: #{ id: id, type: type_ },
        access: access::STATE_SET,
        manufacturer_code: lumi::MANUFACTURER_CODE,
    };
    m += extra;
    if kind == "binary" { binary(m) } else if kind == "numeric" { numeric(m) } else { enum_lookup(m) }
}

fn detection(name, id, what) {
    setting("binary", name, id, "boolean", #{
        value_on: ["ON", 1],
        value_off: ["OFF", 0],
        description: `Enable ${what} event detection (object mode, requires device button press)`,
    })
}

device(#{
    zigbee_model: ["lumi.vibration.agl002"],
    model: "DWZTCGQ11LM",
    vendor: "Aqara",
    description: "Multi-state sensor P100",
    ota: true,

    extend: [
        lumi::manu_specific_cluster(),
        lumi::prevent_reset(),
        lumi::battery(#{ voltage_attribute: 0x17, percentage_attribute: 0x18 }),
        lumi::zigbee_ota(),
        setting("enum", "device_mode", 0x0116, "uint8", #{
            lookup: [["door_window", 3], ["object", 5]],
            description: "Device operating mode",
            entity_category: "config",
        }),
        setting("enum", "door_window_type", 0x01eb, "uint8", #{
            lookup: [["casement_window", 1], ["hopper_window", 2], ["composite_window", 3], ["hinged_door", 4]],
            description: "Door/window type (applies when device_mode = door_window)",
            label: "Door/window type",
            entity_category: "config",
        }),
        setting("numeric", "sensitivity", 0x010c, "uint8", #{
            value_min: 1,
            value_max: 10,
            description: "Detection sensitivity (1 = low, 10 = high)",
            entity_category: "config",
        }),
        setting("numeric", "report_interval", 0x01ec, "uint32", #{
            unit: "s",
            value_min: 5,
            value_max: 300,
            description: "Reporting interval in seconds. Also drives the device's 802.15.4 poll cadence — lower values are more responsive but reduce battery life.",
            entity_category: "config",
        }),
        detection("orientation_detection", 0x01f0, "orientation"),
        detection("movement_detection", 0x01ed, "movement"),
        detection("fall_detection", 0x01d8, "fall"),
        detection("vibration_detection", 0x0107, "vibration"),
        detection("triple_tap_detection", 0x01ef, "triple-tap"),
        setting("enum", "orientation", 0x01f1, "uint8", #{
            lookup: [["face_up", 1], ["face_down", 2], ["vertical", 3], ["tilt", 4]],
            description: "Last reported orientation (relevant when action = orientation)",
            access: access::STATE,
        }),
        // primary actions on closuresDoorLock 0x0055
        action_enum_lookup(#{
            cluster: "closuresDoorLock",
            attribute: #{ id: 0x0055, type: "uint16" },
            action_lookup: [["triple_tap", 0], ["movement", 1], ["vibration", 2], ["orientation", 3], ["fall", 4]],
            extra_actions: ["static"],
        }),
        // `lumiStaticStateAction`: the static-state edge on manuSpecificLumi 0x01F3
        extend(#{ from_zigbee: [#{ cluster: "manuSpecificLumi", types: ["attributeReport"],
                            convert: |msg, meta| if msg.data["499"] == 1 { #{ action: "static" } } }] }),
        binary(#{
            name: "contact",
            cluster: "genOnOff",
            attribute: "onOff",
            value_on: [false, 1],
            value_off: [true, 0],
            description: "Door/window state (door/window mode only)",
            access: access::STATE,
        }),
        setting("enum", "device_posture", 0x01ee, "uint8", #{
            lookup: [["normal", 1], ["abnormal", 2]],
            description: "Door/window mounting orientation check — 'abnormal' if the sensor is incorrectly installed or needs calibration",
            access: access::STATE,
            entity_category: "diagnostic",
        }),
        identify(#{ is_sleepy: true }),
    ],
});
