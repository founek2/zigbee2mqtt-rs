// Shelly SBDW-302C — BLU DoorWindow Outdoor ZB
// Port of the zigbee-herdsman-converters definition (src/devices/shelly.ts).

import "local";

device(#{
    fingerprint: [#{ model_id: "BLU DoorWindow Outdoor ZB", manufacturer_name: "Shelly" }],
    model: "SBDW-302C",
    vendor: "Shelly",
    description: "BLU DoorWindow Outdoor ZB",
    from_zigbee: [
        #{ cluster: "ssIasZone", types: ["commandStatusChangeNotification", "attributeReport", "readResponse"], convert: |msg, meta| local::blu_door_window(msg) },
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
