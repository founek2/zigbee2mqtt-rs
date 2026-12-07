// eWeLink CK-BL702-MSW-01(7010) — CMARS Zigbee smart plug
// Port of the zigbee-herdsman-converters definition (src/devices/ewelink.ts, "CK-BL702-MSW-01(7010)").

import "local";

device(#{
    zigbee_model: ["CK-BL702-MSW-01(7010)", "CK-BL702-MSW-01(7011)-1"],
    model: "CK-BL702-MSW-01(7010)",
    vendor: "eWeLink",
    description: "CMARS Zigbee smart plug",
    white_label: [
        #{ vendor: "Mumubiz", model: "CZV20", description: "Zigbee smart water valve", fingerprint: [#{ model_id: "CK-BL702-MSW-01(7010)" }] },
    ],

    extend: [
        on_off(#{ skip_duplicate_transaction: true }),
        skip_default_response(),
        local::countdown(),
    ],
});
