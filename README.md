# global-logistics-rust

在本地根据运单号格式识别承运商。支持国内和全球两种查询范围，返回按优先级排序的候选公司，并提示是否适合自动填写。无需网络、API 密钥或 PHP 环境。

## 安装

需要 Rust 1.80 或更高版本。相邻目录中的项目可以直接引用本地源码。

```toml
[dependencies]
global-logistics-rust = { path = "../global-logistics-rust" }
```

库代码推送到远端后，也可以使用 Git 依赖。需要固定版本时，可在依赖中添加 Rust 仓库的 `rev`。

```toml
[dependencies]
global-logistics-rust = { git = "https://github.com/aox-lei/global-logistics-rust.git" }
```

## 使用

```rust
use global_logistics_rust::{detect_domestic, detect_global, MatchStatus};

let result = detect_domestic("sf1234567890");
if result.can_auto_fill() {
    if let Some(carrier) = result.best_match() {
        println!("{}", carrier.name); // 顺丰速运
    }
}

let result = detect_global("7730012345678");
assert_eq!(result.status, MatchStatus::Ambiguous);
assert!(!result.can_auto_fill());
for carrier in &result.candidates {
    println!("{} ({})", carrier.name, carrier.code); // 依次为申通、中通
}
```

在本仓库内运行命令行示例，默认查询全球，添加 `--domestic` 仅显示国内候选。

```sh
cargo run --example detect -- 320123456789
cargo run --example detect -- --domestic EA123456789CN
```

## 接口与判断规则

- `detect_global(&str) -> Detection` 返回国内和国际候选。
- `detect_domestic(&str) -> Detection` 仅返回国内候选。若存在国际冲突，国内唯一候选仍需确认。
- `Detection.candidates` 依照上游规则顺序按 `Carrier.code` 去重。每个候选还包含显示名 `name` 和类别 `channel`（`Domestic` 或 `International`）。
- `best_match() -> Option<&Carrier>` 返回第一项。自动填写前请检查 `can_auto_fill()`，并尊重用户已经做出的手动选择。

| `Detection.status` | 含义 | 建议自动填写 |
| --- | --- | --- |
| `Exact` | 匹配已标记的专属前缀，全球只有一个候选 | 是 |
| `Possible` | 仅有一个候选，但属于纯数字、通用格式或有范围外冲突 | 否 |
| `Ambiguous` | 当前范围内有多个候选 | 否 |
| `Unknown` | 当前范围内没有匹配 | 否 |

例如 `JD0001234567890123` 在全球范围依次命中 Yodel 和京东物流。国内查询只显示京东物流，状态为 `Possible`。纯数字单号即使只匹配一家也不会自动填写。

## 覆盖范围与限制

当前包含 187 条规则，对应 180 个承运商编码。同一品牌的不同服务可能使用不同编码。完整的规则、名称和优先级见 [src/rules.rs](src/rules.rs)。

- 国内有 24 条规则，覆盖顺丰速运、极兔、韵达、申通、宅急送、中通快运、丹鸟、中通、优速、天天、苏宁、圆通、京东、菜鸟、壹米滴答、顺心捷达、中铁快运、EMS、中国邮政、百世、德邦、跨越和安能。
- 国际有 163 条规则，覆盖顺丰国际、云途、DHL、UPS、FedEx、USPS、递四方、燕文、菜鸟国际、Royal Mail、日本邮政、PostNL 等 157 个编码。

请用字符串传入单个完整运单号，以保留前导零。识别时去除首尾空白、忽略 ASCII 字母大小写。内嵌空白、全角数字、分隔符及混入的说明文字不做清洗。首次调用时编译规则，后续调用复用同一组正则。

匹配结果只反映内置格式。号段重叠、规则变化或尚未录入的承运商都可能导致误判。`Exact` 也不能证明运单真实有效。本库不联网查询物流轨迹，不校验揽收状态。

## 来源与致谢

感谢 erikwang2013 开源 [global-logistics v2.0.5](https://github.com/erikwang2013/global-logistics/tree/249afa69b90d868cdef1f4446ab6a29e06996bb3)。本项目是独立维护的 Rust 移植版，沿用上游默认识别规则及优先级，增加多候选、国内筛选和自动填写建议。固定提交、移植文件和具体差异见 [NOTICE.md](NOTICE.md)。

## 开源协议

采用 [MIT License](LICENSE)。上游版权归 erikwang2013，Rust 新增代码版权归 global-logistics-rust 贡献者。分发副本或实质性部分时请保留版权声明和完整许可文本。
