// easyiot ZB-RS485 — Zigbee to RS485 controller
// Port of the zigbee-herdsman-converters definition (src/devices/easyiot.ts, "ZB-RS485").

import "local";

device(#{
    fingerprint: [
        #{ model_id: "ZB-RS485", manufacturer_name: "easyiot" },
    ],
    model: "ZB-RS485",
    vendor: "easyiot",
    description: "Zigbee to RS485 controller",
    ota: true,

    exposes: [
        e::text("last_received_command", access::STATE).with_description("Received data"),
        e::text("send_command", access::SET).with_description("Send data"),
        e::composite("rs485_config", "rs485_config", access::SET).with_description("RS485 serial port configuration").with_feature(e::enum_("baud_rate", access::SET, ["1200", "2400", "4800", "9600", "19200", "38400", "57600", "115200", "230400", "460800", "921600"]).with_description("Baud rate (bps)")).with_feature(e::enum_("parity", access::SET, ["none", "even", "odd"]).with_description("Parity (none / even / odd)")).with_feature(e::enum_("stop_bits", access::SET, ["1", "1.5", "2"]).with_description("Stop bits (1 / 1.5 / 2)")),
    ],

    from_zigbee: [local::fz_tunnel_hex("last_received_command")],
    to_zigbee: [local::tz_send_command(), local::tz_serial_config()],
});
