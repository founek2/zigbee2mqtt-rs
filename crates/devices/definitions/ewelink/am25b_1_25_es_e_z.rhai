// eWeLink AM25B-1-25-ES-E-Z — AK Curtain
// Port of the zigbee-herdsman-converters definition (src/devices/ewelink.ts, "AM25B-1-25-ES-E-Z").
// The motor's AK protocol is in base/motor.rhai (herdsman's lib/ewelink.ts).

import "motor";

device(#{
    zigbee_model: ["AM25B-1-25-ES-E-Z", "ZM25-EAZ", "AM25C-1-25-ES-E-Z"],
    model: "AM25B-1-25-ES-E-Z",
    vendor: "eWeLink",
    description: "AK Curtain",
    white_label: [
        #{ vendor: "eWeLink", model: "ZM25-EAZ", fingerprint: [#{ model_id: "ZM25-EAZ" }] },
        #{ vendor: "eWeLink", model: "AM25C-1-25-ES-E-Z", fingerprint: [#{ model_id: "AM25C-1-25-ES-E-Z" }] },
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
    ],

    configure: [motor::configure_lift()],
});
