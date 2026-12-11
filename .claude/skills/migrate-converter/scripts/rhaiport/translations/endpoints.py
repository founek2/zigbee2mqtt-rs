"""`endpoint` functions computing the endpoint names from the device's endpoints: a closure
`|device| #{ name: id }` (`device.endpoints`, `device.get_endpoint(id)`; rhai-api.md)."""

from . import HandTable

PAIRS = [
    # seastar_intelligence.ts 020B0B (herdsman-converters issue 5463)
    (
        "(device) => { const endpoint = device.endpoints.find((e) => e.inputClusters.includes(6))?.ID ?? 1; return { default: endpoint }; }",
        """|device| {
        // the first endpoint with genOnOff (https://github.com/Koenkk/zigbee-herdsman-converters/issues/5463)
        let on_off = device.endpoints.filter(|e| 6 in e.input_clusters);
        #{ "default": if on_off.is_empty() { 1 } else { on_off[0].id } }
    }""",
    ),
    # gledopto.ts GL-C-007-2ID
    (
        "(device) => { if (device.getEndpoint(10) && device.getEndpoint(11) && device.getEndpoint(13)) { return { rgb: 11, white: 10 }; } if (device.getEndpoint(11) && device.getEndpoint(12) && device.getEndpoint(13)) { return { rgb: 11, white: 12 }; } return { rgb: 11, white: 15 }; }",
        """|device| {
        if device.get_endpoint(10) != () && device.get_endpoint(11) != () && device.get_endpoint(13) != () {
            return #{ rgb: 11, white: 10 };
        }
        if device.get_endpoint(11) != () && device.get_endpoint(12) != () && device.get_endpoint(13) != () {
            return #{ rgb: 11, white: 12 };
        }
        #{ rgb: 11, white: 15 }
    }""",
    ),
    # gledopto.ts GL-S-003Z (zigbee2mqtt issues 5169, 5681)
    (
        "(device) => { if (device.getEndpoint(12)) return { default: 12 }; return { default: 11 }; }",
        '|device| #{ "default": if device.get_endpoint(12) != () { 12 } else { 11 } }',
    ),
    # moes.ts ZK-EU-2U
    (
        "(device) => { const hasEndpoint2 = !!device.getEndpoint(2); return { l1: 1, l2: hasEndpoint2 ? 2 : 7 }; }",
        "|device| #{ l1: 1, l2: if device.get_endpoint(2) != () { 2 } else { 7 } }",
    ),
]


ENDPOINTS = HandTable(PAIRS)
