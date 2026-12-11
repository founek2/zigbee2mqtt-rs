// easyiot ZB-RS232 — Zigbee to RS232 controller
// Port of the zigbee-herdsman-converters definition (src/devices/easyiot.ts, "ZB-RS232").

import "local";

device(#{
    fingerprint: [
        #{ model_id: "ZB-RS232", manufacturer_name: "easyiot" },
    ],
    model: "ZB-RS232",
    vendor: "easyiot",
    description: "Zigbee to RS232 controller",
    ota: true,

    exposes: [
        e::text("last_received_command", access::STATE).with_description("Received data"),
        e::text("send_command", access::SET).with_description("Send data"),
        e::composite("rs232_config", "rs232_config", access::SET).with_description("RS232 serial port configuration").with_feature(e::enum_("baud_rate", access::SET, ["1200", "2400", "4800", "9600", "19200", "38400", "57600", "115200", "230400", "460800", "921600"]).with_description("Baud rate (bps)")).with_feature(e::enum_("parity", access::SET, ["none", "even", "odd"]).with_description("Parity (none / even / odd)")).with_feature(e::enum_("stop_bits", access::SET, ["1", "1.5", "2"]).with_description("Stop bits (1 / 1.5 / 2)")),
    ],

    from_zigbee: [local::fz_tunnel_hex("last_received_command")],
    to_zigbee: [local::tz_send_command(), local::tz_serial_config()],
});
