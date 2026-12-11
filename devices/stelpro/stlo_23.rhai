// Stello STLO-23 — Hilo water heater controller
// Port of the zigbee-herdsman-converters definition (src/devices/stello.ts, "STLO-23").
// In the Stelpro folder for the converters of stelpro.ts (devices/stelpro/base).

import "local";

device(#{
    zigbee_model: ["STLO-23"],
    model: "STLO-23",
    vendor: "Stello",
    description: "Hilo water heater controller",

    exposes: [
        e::numeric("peak_demand_icon", access::SET).with_unit("hours").with_description("Set peak demand event icon for the specified number of hours").with_value_min(0).with_value_max(18),
    ],
    to_zigbee: [local::tz_peak_demand_icon()],

    extend: [
        on_off(#{ power_on_behavior: false }),
        electricity_meter(#{ cluster: "metering" }),
    ],
});
