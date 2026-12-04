// OWON WSP403 — Smart plug
// Port of the zigbee-herdsman-converters definition (src/devices/owon.ts, "WSP403").

device(#{
    zigbee_model: ["WSP403-E"],
    model: "WSP403",
    vendor: "OWON",
    description: "Smart plug",
    white_label: [
        #{ vendor: "Oz Smart Things", model: "WSP403" },
    ],

    extend: [
        on_off(#{ power_on_behavior: false }),
        electricity_meter(#{ cluster: "metering" }),
        force_power_source("Mains (single phase)"),
    ],
});
