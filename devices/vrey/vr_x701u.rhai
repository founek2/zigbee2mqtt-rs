// Vrey VR-X701U — 1 gang switch
// Port of the zigbee-herdsman-converters definition (src/devices/vrey.ts, "VR-X701U").

device(#{
    fingerprint: [
        #{ model_id: "TS0001", manufacturer_name: "_TYZB01_reyozfcg" },
        #{ model_id: "TS0001", manufacturer_name: "_TYZB01_4vgantdz" },
    ],
    model: "VR-X701U",
    vendor: "Vrey",
    description: "1 gang switch",

    extend: [
        on_off(),
    ],
});
