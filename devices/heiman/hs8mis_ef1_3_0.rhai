// Heiman HS8MIS-EF1-3.0 — PIR sensor
// Port of the zigbee-herdsman-converters definition (src/devices/heiman.ts, "HS8MIS-EF1-3.0").

import "local";

device(#{
    zigbee_model: ["HS8MIS-EF1-3.0"],
    model: "HS8MIS-EF1-3.0",
    vendor: "Heiman",
    description: "PIR sensor",
    extend: [
        occupancy(),
        local::radar_cluster(),
        local::radar_active_indicator(),
        local::legacy_illuminance(),
        local::radar_delay_time(),
        local::sensitivity(#{}),
    ],
    ota: true,
    configure: local::radar_configure(),
    endpoints: [["default", 1]],
});
