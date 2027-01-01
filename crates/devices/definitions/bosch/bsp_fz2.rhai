// Bosch BSP-FZ2 — Smart plug compact (type F plug)
// Port of the zigbee-herdsman-converters definition (src/devices/bosch.ts, "BSP-FZ2").

import "general";

device(#{
    zigbee_model: ["RBSH-SP-ZB-EU", "RBSH-SP-ZB-FR", "RBSH-SP-ZB-GB"],
    model: "BSP-FZ2",
    vendor: "Bosch",
    description: "Smart plug compact (type F plug)",
    version: "0.0.1",
    white_label: [
        #{ vendor: "Bosch", model: "BSP-EZ2", description: "Smart plug compact (type E plug)", fingerprint: [#{ model_id: "RBSH-SP-ZB-FR" }] },
        #{ vendor: "Bosch", model: "BSP-GZ2", description: "Smart plug compact (type G plug)", fingerprint: [#{ model_id: "RBSH-SP-ZB-GB" }] },
    ],
    ota: true,

    extend: [
        general::custom_metering_cluster(),
        custom_cluster("boschEnergyDevice", 64672, #{ "autoOffEnabled": #{ id: 6, type: 16, write: true }, "autoOffTime": #{ id: 7, type: 33, write: true, max: 65535 }, "ledBrightness": #{ id: 44, type: 32, write: true, max: 255 }, "energySavingModeEnabled": #{ id: 45, type: 16, write: true }, "energySavingModeThreshold": #{ id: 46, type: 33, write: true, max: 65535 }, "energySavingModeTimer": #{ id: 47, type: 35, write: true, max: 4294967295 } }, #{ manufacturer_code: 4617 }),
        bosch::handle_renamed_custom_cluster("boschSpecific", "boschEnergyDevice"),
        on_off(#{ power_on_behavior: true, configure_reporting: true }),
        general::auto_off(),
        electricity_meter(#{ voltage: false, current: false, power: #{ change: 1 }, energy: #{ change: 1 } }),
        general::reset_energy_meters(),
    ],
});
