// Yale YAYRD256HA2619 — Assure lock SL
// Port of the zigbee-herdsman-converters definition (src/devices/yale.ts, "YAYRD256HA2619").

import "local";

device(#{
    zigbee_model: ["YRD256-TSDB"],
    model: "YAYRD256HA2619",
    vendor: "Yale",
    description: "Assure lock SL",

    from_zigbee: [local::fz_yayrd256_alarm()],

    extend: [
        local::lock_extend(#{}, false),
    ],
});
