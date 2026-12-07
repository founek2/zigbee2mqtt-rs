// Schneider Electric NH3516A — Rotary dimmer
// Port of the zigbee-herdsman-converters definition (src/devices/schneider_electric.ts, "NH3516A").

import "local";

device(#{
    zigbee_model: ["NHROTARY/UNIDIM/1"],
    model: "NH3516A",
    vendor: "Schneider Electric",
    description: "Rotary dimmer",
    white_label: [
        #{ vendor: "ELKO", model: "EKO07278" },
        #{ vendor: "ELKO", model: "EKO07279" },
        #{ vendor: "ELKO", model: "EKO07280" },
        #{ vendor: "ELKO", model: "EKO07281" },
        #{ vendor: "ELKO", model: "EKO30198" },
        #{ vendor: "Schneider", model: "WDE002961" },
        #{ vendor: "Schneider", model: "WDE003961" },
        #{ vendor: "Schneider", model: "WDE004961" },
    ],
    ota: true,

    extend: [
        light(#{ effect: false, power_on_behavior: false, color: false, configure_reporting: true, level_config: #{ features: ["on_level", "current_level_startup"] } }),
        lighting_ballast(),
        custom_cluster("lightingBallastCfg", 769, #{ "wiserControlMode": #{ id: 57344, type: 48, manufacturer_code: 4190 } }),
        local::dimming_mode(),
    ],
});
