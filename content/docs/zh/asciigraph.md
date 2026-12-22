---
title: "折线图别手搓：asciigraph 与 asciichart 直接放进 markdown"
desc: "第三篇：ASCII 折线图的现成库——Go 的 asciigraph（有 CLI）与 npm 的 asciichart，怎么用、放进 markdown 是什么样、什么时候该用它、什么时候不该。"
group: how
order: 3
---

<!--
第三篇：asciigraph —— ASCII 折线图。
第一篇字符（textchart）、第二篇 emoji（emojichart），这篇是折线。
-->

想画折线，**别手搓**。我们自己手写过一次 ASCII 折线图：比现成的库丑，量出来还不准。折线有现成的库，两行命令就能用。

## 两种现成的库

| | 库 | 适合 |
|---|---|---|
| **Go** | [guptarohit/asciigraph](https://github.com/guptarohit/asciigraph) —— 有 CLI、零依赖 | 任何地方：一个二进制，管道进去，图出来 |
| **npm** | [asciichart](https://www.npmjs.com/package/asciichart) —— JS 原创，asciigraph 是它的移植 | 已经在 Node 项目里 |

> **坑**：crates.io 上那个同名的 `asciichart` 是**空壳**——0.1.0 版整个文件只有一个 `2 + 2 = 4` 的测试。Rust 里要折线的话，别装它。

## Go：一个二进制，图从管道里出来

```console
$ go install github.com/guptarohit/asciigraph/cmd/asciigraph@latest
```

输入是**一行一个数**（不是一行一串）：

```console
$ printf '4.8\n5.3\n6.1\n7.2\n8.4\n7.8\n7.1\n6.6\n' \
    | asciigraph -c "tun 套件的测试耗时（分钟）" -w 44 -h 8
```

```text
 8.36 ┤                       ╭──╮
 7.91 ┤                     ╭─╯  ╰───╮
 7.47 ┤                   ╭─╯        ╰───╮
 7.02 ┤                ╭──╯              ╰────╮
 6.58 ┤              ╭─╯                      ╰───
 6.13 ┤           ╭──╯
 5.69 ┤        ╭──╯
 5.24 ┤   ╭────╯
 4.80 ┼───╯
          tun 套件的测试耗时（分钟）
```

常用参数：`-w` 宽（列）、`-h` 高（行）、`-c` 标题、`-o` 左边留给 y 轴标签的宽度、`-p` y 轴刻度的小数位、`-sc` 每条序列一个颜色、`-g spectrum` 按值上色。

## npm：几行代码

```js
import asciichart from 'asciichart';

console.log(asciichart.plot([4.8, 5.3, 6.1, 7.2, 8.4, 7.8, 7.1, 6.6]));
```

```text
       8.40 ┤   ╭─╮
       7.20 ┤  ╭╯ ╰─
       6.00 ┤ ╭╯
       4.80 ┼─╯
```

这就是本站用的那个库（[asciichart](https://www.npmjs.com/package/asciichart)）：`plot(series, {offset, height, width, format})`，还能给每条序列上色。

## 放进 markdown 就是一个代码块

纯 ASCII，**任何等宽字体里都对齐**，不需要渲染器、不需要网络：

````markdown
```text
       8.40 ┤   ╭─╮
       7.20 ┤  ╭╯ ╰─
       6.00 ┤ ╭╯
       4.80 ┼─╯
```
````

这也是它比 emoji 强的地方：emoji 一个字形两格、宽度还不一致；ASCII 一个字符一格，放进任何地方都稳。

## 什么时候用它

- **一串随时间变化的数，要看形状** —— 拐点、斜率、周期、回落。折线是唯一能把"斜率"画出来的形式。
- **点数够** —— 至少四五个点，两个点的"折线"是一条斜杠，没有信息。
- **要放进 markdown 或代码块** —— 纯 ASCII，不挑字体。

## 什么时候别用

- **要精确值** —— y 轴上的刻度是**坐标**，不是数据点。精确值要另给一行数字。
- **离散数据** —— 序列不是连续过程就别连线（见[规矩](/zh/docs/rules/)）。
- **点数很少** —— 三个点以下，用一行数字或一个 sparkline 更省事。
- **要交互或要刻度** —— 换 SVG。

## 它和 textchart 的 sparkline 差在哪

| | asciigraph | textchart 的 sparkline |
|---|---|---|
| 形状 | 一张独立的图 | 表格里的**一列** |
| 用途 | 单独讲一件事 | 一行一个对象，横向比较很多条 |
| 数量 | 一条序列 | 十几条序列并排 |

一列 sparkline 抵得上一叠折线图——**但如果只有一条序列、而且它本身就是主角**，那就用 asciigraph，它有坐标轴。

## 收一句

折线用库，不用手搓；纯 ASCII 往 markdown 里一贴就成立。要横向比较很多条序列，回 textchart 的 sparkline。
