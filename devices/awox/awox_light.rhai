// AwoX AwoX-light — Generic light
// Port of the zigbee-herdsman-converters definition (src/devices/awox.ts, "AwoX-light").

device(#{
    fingerprint: [
        #{ type: "Router", manufacturer_name: "AwoX", model_id: "TLSR82xx", endpoints: [#{ id: 1, profile_id: 260, device_id: 258 }, #{ id: 3, profile_id: 49152, device_id: 258 }] },
        #{ type: "Router", manufacturer_name: "AwoX", model_id: "TLSR82xx", endpoints: [#{ id: 1, profile_id: 260, device_id: 257 }, #{ id: 3, profile_id: 4751, device_id: 257 }] },
    ],
    model: "AwoX-light",
    vendor: "AwoX",
    description: "Generic light",
    white_label: [
        #{ vendor: "EGLO", model: "12229" },
        #{ vendor: "EGLO", model: "12256" },
    ],

    extend: [
        light(),
    ],
});
