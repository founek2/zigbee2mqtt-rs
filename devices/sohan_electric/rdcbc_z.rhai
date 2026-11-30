// SOHAN Electric RDCBC/Z — DIN circuit breaker (1 pole / 2 poles)
// Port of the zigbee-herdsman-converters definition (src/devices/sohan_electric.ts, "RDCBC/Z").

device(#{
    fingerprint: [
        #{ model_id: "TS0001", manufacturer_name: "_TZ3000_bezfthwc" },
    ],
    model: "RDCBC/Z",
    vendor: "SOHAN Electric",
    description: "DIN circuit breaker (1 pole / 2 poles)",

    extend: [
        on_off(),
    ],
});
