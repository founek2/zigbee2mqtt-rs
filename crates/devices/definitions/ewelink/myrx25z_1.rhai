// eWeLink MYRX25Z-1 — Reax Curtain
// Port of the zigbee-herdsman-converters definition (src/devices/ewelink.ts, "MYRX25Z-1").
// The motor's Raex protocol is in base/motor.rhai (herdsman's lib/ewelink.ts).

import "motor";

device(#{
    zigbee_model: ["MYRX25Z-1"],
    model: "MYRX25Z-1",
    vendor: "eWeLink",
    description: "Reax Curtain",
    ota: true,

    extend: [
        motor::cluster(),
        force_power_source("Battery"),
        battery(#{ voltage: true, voltage_reporting: true, percentage_reporting_config: #{ min: 3600, max: 7200, change: 2 }, voltage_reporting_config: #{ min: 3600, max: 7200, change: 100 } }),
        window_covering(#{ controls: ["lift"], configure_reporting: false, cover_mode: false, cover_inverted: true }),
        motor::mode("customClusterEwelink", "protocolData"),
        motor::calibration("customClusterEwelink", "protocolData"),
        motor::info("customClusterEwelink"),
        motor::speed("customClusterEwelink", "protocolData", 1, 3),
    ],

    configure: [
        zcl::bind("customClusterEwelink", #{ endpoint: 1 }),
        motor::configure_lift(),
    ],
});
