# 来源及移植说明

本库由 global-logistics-rust 贡献者独立维护。上游为 erikwang2013 的 [global-logistics](https://github.com/erikwang2013/global-logistics)，使用 MIT 许可证。移植基线为 [v2.0.5，提交 249afa69b90d868cdef1f4446ab6a29e06996bb3](https://github.com/erikwang2013/global-logistics/tree/249afa69b90d868cdef1f4446ab6a29e06996bb3)。

Copyright (c) 2026 erikwang2013

Copyright (c) 2026 global-logistics-rust contributors

[LICENSE](LICENSE) 保留了上游完整的 MIT 文本和版权声明，并说明 Rust 新增代码使用相同许可。

## 文件对应关系

| 固定版本的上游文件 | 本库文件 | 移植内容 |
| --- | --- | --- |
| [src/Resources/detector-rules.php][rules] | `src/rules.rs` | 全部 187 条规则、承运商编码、类别和原始排列顺序。部分显示名取自规则注释 |
| [src/Detector.php][detector] | `src/detector.rs` | 按顺序匹配默认规则 |
| [src/Channel.php][channel]、[src/Detection.php][result] | `src/carrier.rs` | 国内与国际类别、匹配结果 |
| [tests/Unit/DetectorTest.php][tests] | `tests/upstream.rs` | 182 个命中样例和 2 个未命中样例，另补 6 个首选命中样例 |
| [LICENSE][license] | `LICENSE` | 上游 MIT 许可及版权 |

## Rust 版本的行为变化

- 对单号去除首尾空白并将 ASCII 字母转为大写。数字限定为 ASCII。用等价的两种首位组合排除以 77 开头的 DHL 十位数字单号，无需负向前瞻。
- 一次匹配全部规则，按编码去重，保留首选顺序。全球查询的首个候选对应上游在相同标准化输入下的结果。无匹配时返回空候选和 `Unknown`。
- 新增可读名称、国内筛选、匹配状态和自动填写建议。专属前缀标记由 Rust 项目维护，过滤国际候选不会消除其对国内判断的影响。
- 只移植默认运单格式识别。未移植自定义规则构造器、对应自定义测试、联网查询和物流公司适配器。

[rules]: https://github.com/erikwang2013/global-logistics/blob/249afa69b90d868cdef1f4446ab6a29e06996bb3/src/Resources/detector-rules.php
[detector]: https://github.com/erikwang2013/global-logistics/blob/249afa69b90d868cdef1f4446ab6a29e06996bb3/src/Detector.php
[channel]: https://github.com/erikwang2013/global-logistics/blob/249afa69b90d868cdef1f4446ab6a29e06996bb3/src/Channel.php
[result]: https://github.com/erikwang2013/global-logistics/blob/249afa69b90d868cdef1f4446ab6a29e06996bb3/src/Detection.php
[tests]: https://github.com/erikwang2013/global-logistics/blob/249afa69b90d868cdef1f4446ab6a29e06996bb3/tests/Unit/DetectorTest.php
[license]: https://github.com/erikwang2013/global-logistics/blob/249afa69b90d868cdef1f4446ab6a29e06996bb3/LICENSE
