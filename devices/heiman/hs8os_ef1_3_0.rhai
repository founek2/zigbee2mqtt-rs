// Heiman HS8OS-EF1-3.0 — Human presence sensor
// Port of the zigbee-herdsman-converters definition (src/devices/heiman.ts, "HS8OS-EF1-3.0").

import "local";

device(#{
    zigbee_model: ["HS8OS-EF1-3.0"],
    model: "HS8OS-EF1-3.0",
    vendor: "Heiman",
    description: "Human presence sensor",
    extend: [
        occupancy(),
        local::radar_cluster(),
        local::radar_active_indicator(),
        local::radar_sensitivity(),
        local::legacy_illuminance(),
        numeric(#{ name: "radar_delay_time", cluster: "msOccupancySensing", attribute: #{ id: 0x0020, type: 0x21 },
            description: "Occupied to unoccupied delay", value_min: 60, value_max: 3600, access: "ALL" }),
    ],
    from_zigbee: [],
    to_zigbee: [],
    ota: true,
    exposes: [],
    configure: local::radar_configure(),
    endpoints: [["default", 1]],
});
