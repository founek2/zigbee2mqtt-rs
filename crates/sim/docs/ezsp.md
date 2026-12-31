# EZSP

The commands a host gives an EmberZNet stick, and the callbacks it gets. One EZSP frame is the data of one
ASH frame ([ash.md](ash.md)).

Source: [EZSP Reference Guide](https://docs.silabs.com/zigbee/8.2.2/sisdk-ezsp-reference-guide/) (EmberZNet 8),
[UG100](https://www.silabs.com/documents/public/user-guides/ug100-ezsp-reference-guide.pdf) (before that).
Code: `src/ezsp/`.

## Frames

```
sequence (1) | frame control (2) | frame ID (2) | parameters
```

Numbers are little endian. In a response, bit 7 of the first control byte is set. Bit 4 is set as well in a
callback, which the stick sends on its own. The second control byte is 0x01, the version of this format.

The first command after a reset is always `version`, in the older short format: sequence, control (1 byte) and
frame ID 0x00 (1 byte). The stick answers with its protocol version. The host then repeats `version` in the
long format, with that version, and stays with the long format. Until it did, the simulator sends no
callbacks.

A command the stick doesn't know is answered with `invalidCommand` (0x0058) and the reason 0x31.

## Versions

| Protocol | Reported as | Differences that matter here |
|---|---|---|
| 8 to 12 | EmberZNet 6.7.10 | keys through `getKey` and the key table; Ember status codes of 1 byte |
| 13 | EmberZNet 7.4.4 | keys through the security manager (`exportKey`, `importLinkKey`, `importTransientKey`, ..) |
| 14 and up | EmberZNet 8.0.2 | status codes of 4 bytes (`sl_status_t`); longer send commands and incoming messages |

The key commands of the other side of protocol 13 get `invalidCommand`, as on a real stick.

## After a reset

The network, the link keys and a written IEEE address stay. The endpoints, the policies, the transient keys, the
multicast table and the initial security state are gone, so the host has to set them again.

| Area | What the simulator does |
|---|---|
| `networkInit` | resumes the stored network and reports `NETWORK_UP`; without one it answers "not joined" |
| `formNetwork` | needs `setInitialSecurityState` before it, and no stored network |
| `leaveNetwork` | forgets the network and its devices, then reports `NETWORK_DOWN` |
| Custom IEEE address | a manufacturing token that can be written once; it takes effect at the next reset |
| Frame counter | kept in steps of 4096: `networkInit` continues one step above the stored value. After a restore (the counter given with `setValue`) the stored value stands still until the next `networkInit`. The original authors saw this on EmberZNet 7.4.5 |

Configuration values, concentrator and radio power are accepted and ignored. `getConfigurationValue` knows
only the size of the key table, `getValue` only the version.

## Joining

`permitJoining` opens the stick itself. Routers are opened by a ZDO broadcast. A device gets in when the
trust center policy allows joins and a key fits: the transient key for "any device" (an IEEE address of all
ones) has to be the well-known `ZigBeeAlliance09`, and a device with an install code needs the key imported
for its address.

The host hears, in order:

1. `trustCenterJoinHandler`: device and parent.
2. `childJoinHandler`, for an end device that joined through the stick.
3. `zigbeeKeyEstablishmentHandler`, for a Zigbee 3.0 device that asked for its own link key.
4. `incomingMessageHandler` with the device's announce.

A device that comes back is a "secured rejoin" in the first callback. One that leaves is "device left".
A device that gets in through an open router while the trust center policy doesn't allow joins (herdsman
puts it back to rejoins only when joining closes, a router may stay open longer) is refused: the host
hears a `trustCenterJoinHandler` with the decision "deny join" (2), and the device stays out. A wrong
install code key is refused silently: the trust center doesn't know.

## Messages

| Command | ID | `messageSentHandler` |
|---|---|---|
| `sendUnicast` | 0x0034 | OK when acknowledged, "delivery failed" when not, or when a sleeping device didn't ask for it in time |
| `sendBroadcast` | 0x0036 | OK |
| `sendMulticast` | 0x0038 | OK |

The answer to the command itself only says that the stick took the frame: "network down" without a network,
"message limit reached" (0x72, from protocol 14 on 0x0C03) while it is busy. It carries the APS sequence number the
stick gave the frame. `messageSentHandler` has the same number in its APS frame, so the host can tell which frame it
is about.

An incoming group message reaches the host only if the group is in the multicast table
(`setMulticastTableEntry`, 0x0064). An entry with endpoint 0 is free.

## Left out

Touchlink (`setChannel`, raw and inter-PAN frames), Green Power, source routes, fragmented messages, the
binding and address tables, and counters. These commands get `invalidCommand`, except where the list above says
they are accepted.
