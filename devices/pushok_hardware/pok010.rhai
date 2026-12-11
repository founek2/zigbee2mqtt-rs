// PushOk Hardware POK010 — Water level and temperature sensor
// Port of the zigbee-herdsman-converters definition (src/devices/pushok.ts, "POK010").

import "local";

device(#{
    zigbee_model: ["POK010"],
    model: "POK010",
    vendor: "PushOk Hardware",
    description: "Water level and temperature sensor",
    ota: true,

    extend: [
        binary(#{ name: "contact", value_on: ["ON", 1], value_off: ["OFF", 0], cluster: "genBinaryInput", attribute: "presentValue", description: "Indicates if the contact is closed (= true) or open (= false)", access: "STATE_GET", reporting: false }),
        temperature(#{ reporting: false }),
        numeric(#{ name: "humidity", cluster: "msRelativeHumidity", attribute: "measuredValue", reporting: false, description: "Measured relative humidity", unit: "%", scale: 100, access: "STATE" }),
        battery(#{ percentage: true, voltage: true, low_status: false, percentage_reporting: false }),
        local::pulse_counter(),
        enum_lookup(#{ name: "operating_mode", lookup: [["contact", 1], ["counter", 2]], cluster: "genMultistateInput", attribute: "presentValue", description: "Operating mode: contact sensor or pulse counter", access: "ALL", reporting: false }),
    ],
});
