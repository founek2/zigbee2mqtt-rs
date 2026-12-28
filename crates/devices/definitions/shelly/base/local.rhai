// Shelly code shared by several scripts: `shellyModernExtend.shellyLightLevel` and the
// `fzLocal` of the BLU door / window sensors in zigbee-herdsman-converters' src/devices/shelly.ts.

// shellyModernExtend.shellyLightLevel(): coarse light level on Shelly's custom cluster 0xFC21
fn shelly_light_level() {
    [
        custom_cluster("shellyLightLevel", 0xfc21, #{
            lightLevel: #{ id: 0x0000, type: "uint8" },
            darkThreshold: #{ id: 0x0001, type: "uint24", write: true },
            brightThreshold: #{ id: 0x0002, type: "uint24", write: true },
        }, #{ manufacturer_code: 5264 }),
        enum_lookup(#{
            name: "light_level",
            cluster: "shellyLightLevel",
            attribute: "lightLevel",
            lookup: [["dark", 0], ["twilight", 1], ["bright", 2]],
            description: "Coarse light level",
            reporting: #{ min: "1_MINUTE", max: 900, change: 0 },
            access: "STATE_GET",
        }),
        numeric(#{
            name: "dark_threshold",
            cluster: "shellyLightLevel",
            attribute: "darkThreshold",
            value_min: 0,
            value_max: 65535,
            description: "Lux threshold below which light level is dark",
            unit: "lx",
            access: "ALL",
        }),
        numeric(#{
            name: "bright_threshold",
            cluster: "shellyLightLevel",
            attribute: "brightThreshold",
            value_min: 0,
            value_max: 65535,
            description: "Lux threshold above which light level is bright",
            unit: "lx",
            access: "ALL",
        }),
    ]
}

// fzLocal.blu_door_window: zone type 0x0016 (door / window handle), ZigBee spec table 8-7:
// alarm1=0 alarm2=0 -> closed, alarm1=1 alarm2=0 -> tilted (partly open), alarm1=1 alarm2=1 -> open
fn blu_door_window(msg) {
    let zone_status = if "zonestatus" in msg.data { msg.data.zonestatus } else { msg.data.zoneStatus };
    if type_of(zone_status) == "()" {
        return ();
    }
    let alarm1 = (zone_status & 1) > 0;
    let alarm2 = (zone_status & 2) > 0;
    let position = if !alarm1 && !alarm2 { "closed" } else if alarm1 && !alarm2 { "tilted" } else { "open" };
    #{ contact: position == "closed", handle_position: position, battery_low: (zone_status & 8) > 0 }
}
