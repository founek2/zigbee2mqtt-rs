// Schneider Electric NH3526 — Motion sensor with switch
// Port of the zigbee-herdsman-converters definition (src/devices/schneider_electric.ts, "NH3526").

import "local";

device(#{
    zigbee_model: ["NHMOTION/SWITCH/1"],
    model: "NH3526",
    vendor: "Schneider Electric",
    description: "Motion sensor with switch",
    white_label: [
        #{ vendor: "ELKO", model: "EKO06988" },
        #{ vendor: "ELKO", model: "EKO06989" },
        #{ vendor: "ELKO", model: "EKO06990" },
        #{ vendor: "ELKO", model: "EKO06991" },
        #{ vendor: "LK", model: "545D6306" },
    ],
    ota: true,

    extend: [
        on_off(#{ power_on_behavior: false, configure_reporting: true }),
        illuminance(),
        occupancy(#{ pir_config: ["otu_delay"] }),
        custom_cluster("occupancyConfiguration", 65305, #{ "ambienceLightThreshold": #{ id: 0, type: 33 }, "occupancyActions": #{ id: 1, type: 48 }, "unoccupiedLevelDflt": #{ id: 2, type: 32 }, "unoccupiedLevel": #{ id: 3, type: 32 } }, #{ manufacturer_code: 4190 }),
        local::occupancy_configuration(),
    ],
});
