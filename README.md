## 水月回家！基于 PRTS Wiki 的商店信物追踪与识别节点

这是一个 Rust 服务，用来定时检查 PRTS Wiki 的采购中心页面！

```text
https://prts.wiki/w/采购中心
```

当页面中出现监听列表里的任意字符串时，服务会在控制台打印通知！服务同时提供 `/have` GET 路由，用来判断当前缓存页面里是否包含指定内容！

快点来为你最心爱的干员添加商店信物监听器吧！

## 功能

- 每 24 小时自动抓取一次 PRTS Wiki 采购中心页面
- 监听内容从 `HAVE` 环境变量读取，支持逗号分隔多个关键词
- 本地开发时也可以从同目录 `.env` 读取配置
- 提供 `/have?have=...` 查询接口
- Docker Compose 部署时默认使用 `33399` 端口
- 默认加入外部 Docker 网络 `iidx-net`
- GitHub Actions 支持通过 SSH 自动部署

## 配置

本地创建 `.env`：

```env
HAVE="特种皇家信物,采购中心"
```

说明：

- `HAVE` 是监听列表
- 多个关键词用英文逗号 `,` 分隔
- 服务启动时优先读取环境变量 `HAVE`
- 如果没有环境变量 `HAVE`，才会读取当前目录的 `.env`

## 本地运行

安装 Rust 后执行：

```bash
cargo run
```

默认监听地址：

```text
http://127.0.0.1:33399
```

如果要临时指定监听内容：

```bash
HAVE="特种皇家信物,采购中心" cargo run
```

如果要改端口：

```bash
PORT=33399 HAVE="特种皇家信物" cargo run
```

停止服务：

```text
Ctrl + C
```

## 接口

### GET `/have`

查询当前缓存页面中是否包含指定内容。

示例：

```bash
curl --noproxy '*' -G \
  --data-urlencode 'have=特种皇家信物' \
  http://127.0.0.1:33399/have
```

返回：

```json
{"message":"true"}
```

或：

```json
{"message":"false"}
```

`have` 参数也支持逗号分隔。只要任意一个关键词命中，就返回 `true`：

```bash
curl --noproxy '*' -G \
  --data-urlencode 'have=特种皇家信物,采购中心' \
  http://127.0.0.1:33399/have
```

## Docker Compose

首次启动前创建网络：

```bash
docker network create iidx-net
```

启动：

```bash
docker compose up -d --build
```

查看日志：

```bash
docker compose logs -f
```

停止：

```bash
docker compose down
```

`docker-compose.yml` 默认映射：

```text
宿主机 33399 -> 容器 33399
```

## GitHub Actions 部署

部署 workflow 位于：

```text
.github/workflows/deploy.yml
```

需要在 GitHub Repo Secrets 中配置：

```text
SSH_HOST
SSH_PORT
SSH_KEY
SSH_USER
HAVE
```

含义：

- `SSH_HOST`：服务器地址
- `SSH_PORT`：SSH 端口
- `SSH_KEY`：SSH 私钥内容
- `SSH_USER`：SSH 用户名
- `HAVE`：监听列表，例如 `特种皇家信物,采购中心`

推送到 `main` 或 `master` 后会自动部署，也可以在 GitHub Actions 页面手动触发 `workflow_dispatch`。

部署目录：

```text
~/mizuki-gohome
```

部署流程会：

- 打包当前源码
- 上传到服务器
- 在服务器写入 `.env`
- 确保 `iidx-net` 网络存在
- 执行 `docker compose up -d --build`
- 清理无用 Docker 镜像

## 构建检查

本地检查：

```bash
cargo fmt --check
cargo build --locked
docker compose config
```
