// Aqara KQJCMB11LM — Air monitoring panel S1
// Port of the zigbee-herdsman-converters definition (src/devices/lumi.ts, "lumi.airm.fhac01"):
// fz.temperature, fz.humidity and lumi_pm25 / lumi_co2 (ported below).

device(#{
    zigbee_model: ["lumi.airm.fhac01"],
    model: "KQJCMB11LM",
    vendor: "Aqara",
    description: "Air monitoring panel S1",
    ota: true,

    exposes: [
        e::temperature(),
        e::humidity(),
        e::numeric("pm25", access::STATE).with_label("PM25").with_unit("µg/m³").with_description("Measured PM2.5 (particulate matter) concentration"),
        e::co2(),
    ],

    from_zigbee: [
        fz::temperature(),
        fz::humidity(),
        // lumi_pm25: falsy values (0) are not published
        #{ cluster: "pm25Measurement", types: ["attributeReport", "readResponse"],
           convert: |msg, meta| if msg.data.measuredValue != () && msg.data.measuredValue != 0 { #{ pm25: msg.data.measuredValue } } },
        // lumi_co2
        #{ cluster: "msCO2", types: ["attributeReport", "readResponse"],
           convert: |msg, meta| #{ co2: msg.data.measuredValue.to_float().floor().to_int() } },
    ],

    extend: [lumi::zigbee_ota()],
});
