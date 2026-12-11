// Heiman HS8MLS-EF1-3.0 — PIR sensor with night light
// Port of the zigbee-herdsman-converters definition (src/devices/heiman.ts, "HS8MLS-EF1-3.0").

import "local";

device(#{
    zigbee_model: ["HS8MIS-86-EF1-3.0"],
    model: "HS8MLS-EF1-3.0",
    vendor: "Heiman",
    description: "PIR sensor with night light",
    extend: [
        occupancy(),
        on_off(),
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
