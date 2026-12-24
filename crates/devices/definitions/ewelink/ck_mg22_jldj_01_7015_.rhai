// eWeLink CK-MG22-JLDJ-01(7015) — Dooya Curtain
// Port of the zigbee-herdsman-converters definition (src/devices/ewelink.ts, "CK-MG22-JLDJ-01(7015)").
// The motor's Dooya protocol is in base/motor.rhai (herdsman's lib/ewelink.ts).

import "motor";

device(#{
    zigbee_model: ["CK-MG22-JLDJ-01(7015)", "CK-MG22-Z310EE07DOOYA-01(7015)", "MYDY25Z-1", "Grandekor Smart Curtain Grandekor"],
    model: "CK-MG22-JLDJ-01(7015)",
    vendor: "eWeLink",
    description: "Dooya Curtain",
    white_label: [
        #{ vendor: "eWeLink", model: "CK-MG22-Z310EE07DOOYA-01(7015)", fingerprint: [#{ model_id: "CK-MG22-Z310EE07DOOYA-01(7015)" }] },
        #{ vendor: "eWeLink", model: "MYDY25Z-1", fingerprint: [#{ model_id: "MYDY25Z-1" }] },
        #{ vendor: "eWeLink", model: "Grandekor Smart Curtain Grandekor", fingerprint: [#{ model_id: "Grandekor Smart Curtain Grandekor" }] },
    ],
    ota: true,

    extend: [
        motor::cluster(),
        force_power_source("Battery"),
        battery(#{ voltage: true, voltage_reporting: true, percentage_reporting_config: #{ min: 3600, max: 7200, change: 2 }, voltage_reporting_config: #{ min: 3600, max: 7200, change: 100 } }),
        window_covering(#{ controls: ["lift"], configure_reporting: false, cover_mode: false, cover_inverted: true }),
        motor::reverse(),
        motor::mode("customClusterEwelink", "protocolData"),
        motor::calibration("customClusterEwelink", "protocolData"),
        motor::info("customClusterEwelink"),
        motor::speed("customClusterEwelink", "protocolData", 0, 14),
    ],

    configure: [motor::configure_lift()],

    // Query the maximum level supported for speed adjustment
    on_event: [#{ events: ["deviceInterview"], actions: [zcl::command("customClusterEwelink", "protocolData", #{ data: [2, 0x0e, 0] }, #{ endpoint: 1 })] }],
});
