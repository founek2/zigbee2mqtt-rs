// Shelly SBDW-302C — BLU DoorWindow Outdoor ZB
// Port of the zigbee-herdsman-converters definition (src/devices/shelly.ts).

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

device(#{
    fingerprint: [#{ model_id: "BLU DoorWindow Outdoor ZB", manufacturer_name: "Shelly" }],
    model: "SBDW-302C",
    vendor: "Shelly",
    description: "BLU DoorWindow Outdoor ZB",
    from_zigbee: [
        #{ cluster: "ssIasZone", types: ["commandStatusChangeNotification", "attributeReport", "readResponse"], convert: |msg, meta| blu_door_window(msg) },
    ],
    exposes: [
        e::contact(),
        e::enum_("handle_position", access::STATE, ["closed", "tilted", "open"])
            .with_description("Handle position: closed, tilted (partly open), or open"),
        e::battery_low(),
    ],
    extend: [battery(), identify()],
    configure: [zcl::read("ssIasZone", ["zoneStatus"])],
});
