---
title: "textchart —— 数据在纯文本里照样有形状"
desc: "图不一定要是图片：需要渲染器的地方用 SVG，终端、日志、git diff、邮件里用字符画，它不需要任何东西就能成立。"
---

# 图不一定要是图片

**同一份数据可以画出四种样子，数字只有一份。**

需要渲染器和网络的地方用 SVG。终端、日志、git diff、纯文本邮件里没有渲染器——那里用字符画，它不需要任何东西就能成立。

## 今天就能用起来

```bash
git clone https://github.com/textchart/textchart.github.io
cd textchart.github.io/backend
cargo build --release
./target/release/textchart render ../demos/gonet-code-stats.json
```

```text
开发 ███████████████████░░░░░     10,192   42.9%
测试 ████████████████████████     12,841   54.1%
构建 █░░░░░░░░░░░░░░░░░░░░░░░        697    2.9%
```

输入是一份 JSON（叫 **spec**），输出是字符。想放进表格单元格就加 `--mode emoji --cell`，想连数据一起带走就加 `--with-source`。

> crates.io 与 npm 上暂时还没有发布（名字被别的包占了），所以现在从源码跑。

## 同一份数据，四种后端

下面是连续 8 次构建里 `tun` 套件的测试耗时（示例数据）。

**textchart —— 字符**

{{demo:build-duration}}

**asciichart —— 折线**

{{asciichart:build-duration}}

**mermaid —— 源码**

{{mermaid:build-duration}}

**draw —— SVG**

{{draw:build-duration}}

四份输出的数字是同一份：最高 8.4，最低 4.8，末尾 6.6。字符版给的是形状，asciichart 给的是折线，mermaid 给的是能进 PR review 的源码，draw 给的是能改数、能刻度的图。

**数据本身**（这也是能喂给所有后端的那份文档）· {{datalink:build-duration}}

## 一条规矩，贯穿全站

**只放条形、不放数字的地方，AI 就废了。**

字符是有损编码：`🟦🟦🟦⬜⬜⬜⬜⬜⬜⬜` 反推不出 32%。所以每一次画图，旁边都跟着精确值，或者一个能拿到数据的链接。人读形状，AI 读数字，两边都不吃亏。

## 文档
