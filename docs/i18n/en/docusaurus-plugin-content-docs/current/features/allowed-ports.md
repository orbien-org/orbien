---
sidebar_position: 6
sidebar_label: Allowed Ports
title: Allowed Ports
---

# Allowed Ports

Restrict the remote ports that clients can use.

## Example

Server:

```toml
# orbien-server.toml
listen = "0.0.0.0:9527"
allowPorts = "10000-20000,9000,15000-16000"
```

Client:

Leave `remotePort` empty or set it to `0` to let the server assign a free port automatically.

```toml
# orbien.toml
server = "YOUR_SERVER_IP:9527"

[[tunnels]]
name = "ssh"
protocol = "tcp"
service = "127.0.0.1:22"
#remotePort = 9000
```

## Parameters

| Parameter    | Required | Default       | Description                                                          |
|--------------|----------|---------------|----------------------------------------------------------------------|
| `allowPorts` | No      | empty (unrestricted) | Allowed port ranges, e.g. `10000-20000,8080`; separate multiple segments with commas |
