---
sidebar_position: 6
sidebar_label: 端口限制
title: 端口限制
---

# 端口限制

限制客户端可使用的远程端口范围。

## 示例

服务端：

```toml
# orbien-server.toml
listen = "0.0.0.0:9527"
allowPorts = "10000-20000,9000,15000-16000" # 端口限制
```
客户端：

远程端口留空或者为`0`时，服务端会自动分配。

```toml
# orbien.toml
server = "YOUR_SERVER_IP:9527"

[[tunnels]]
name = "ssh"
protocol = "tcp"
service = "127.0.0.1:22"
#remotePort = 9000
```

## 参数

| 参数         | 必填 | 默认值       | 说明                                            |
|--------------|------|--------------|-------------------------------------------------|
| `allowPorts` | 否   | 空（不限制） | 端口限制，如 `10000-20000,8080`；多段用逗号分隔 |
