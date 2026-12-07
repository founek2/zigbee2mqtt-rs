// Schneider Electric NH3527A — Motion sensor with dimmer
// Port of the zigbee-herdsman-converters definition (src/devices/schneider_electric.ts, "NH3527A").

import "local";

device(#{
    zigbee_model: ["NHMOTION/DIMMER/1"],
    model: "NH3527A",
    vendor: "Schneider Electric",
    description: "Motion sensor with dimmer",
    white_label: [
        #{ vendor: "ELKO", model: "EKO07250" },
        #{ vendor: "ELKO", model: "EKO07251" },
        #{ vendor: "ELKO", model: "EKO07252" },
        #{ vendor: "ELKO", model: "EKO07253" },
        #{ vendor: "ELKO", model: "EKO30199" },
        #{ vendor: "Exxact", model: "WDE002962" },
        #{ vendor: "Exxact", model: "WDE003962" },
    ],
    ota: true,

    extend: [
        light(#{ effect: false, power_on_behavior: false, color: false, configure_reporting: true, level_config: #{ features: ["on_level", "current_level_startup"] } }),
        lighting_ballast(),
        illuminance(),
        occupancy(#{ pir_config: ["otu_delay"] }),
        custom_cluster("occupancyConfiguration", 65305, #{ "ambienceLightThreshold": #{ id: 0, type: 33 }, "occupancyActions": #{ id: 1, type: 48 }, "unoccupiedLevelDflt": #{ id: 2, type: 32 }, "unoccupiedLevel": #{ id: 3, type: 32 } }, #{ manufacturer_code: 4190 }),
        local::occupancy_configuration(),
        custom_cluster("lightingBallastCfg", 769, #{ "wiserControlMode": #{ id: 57344, type: 48, manufacturer_code: 4190 } }),
        local::dimming_mode(),
    ],
});
