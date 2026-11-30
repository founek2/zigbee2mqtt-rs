// NodOn SDC-4-1-00 — Dry contact sensor
// Port of the zigbee-herdsman-converters definition (src/devices/nodon.ts, "SDC-4-1-00").

device(#{
    zigbee_model: ["SDC-4-1-00"],
    model: "SDC-4-1-00",
    vendor: "NodOn",
    description: "Dry contact sensor",
    ota: true,

    extend: [
        battery(#{ voltage_reporting: true }),
        binary(#{ name: "dry_contact", cluster: "genBinaryInput", attribute: "presentValue", reporting: #{ min: 0, max: 3600, change: 1 }, value_on: ["contact_closed", 1], value_off: ["contact_open", 0], description: "State of the dry contact, closed or open.", access: "STATE_GET" }),
    ],
});
