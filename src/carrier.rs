// Adapted from erikwang2013/global-logistics v2.0.5, src/{Channel,Detection}.php.
// Copyright (c) 2026 erikwang2013. MIT License. See LICENSE and NOTICE.md.

/// 上游规则对物流服务的分类。同一品牌的国内和国际服务可以有不同编码。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Channel {
    /// 中国国内服务。
    Domestic,
    /// 国际服务及其他国家和地区的本地服务。
    International,
}

/// 一个与输入格式匹配的承运商。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Carrier {
    /// 上游的承运商编码，例如 `sf`。
    pub code: &'static str,
    /// 用于显示的名称，例如「顺丰速运」。
    pub name: &'static str,
    /// 该服务所属的物流类别。
    pub channel: Channel,
}

/// 依据格式和候选数量得出的建议，不代表实际揽收或运单有效性。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MatchStatus {
    /// 专属前缀匹配，且在全部规则中只有一个承运商。
    Exact,
    /// 当前范围内只有一个候选，但格式通用或有范围外冲突。
    Possible,
    /// 当前范围内有多个候选。
    Ambiguous,
    /// 当前范围内没有候选。
    Unknown,
}

/// 一次识别的结果。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Detection {
    /// 当前查询范围内的匹配状态。
    pub status: MatchStatus,
    /// 按上游优先级排序、按承运商编码去重的候选列表。
    pub candidates: Vec<Carrier>,
}

impl Detection {
    /// 返回优先级最高的候选。自动填写前还应检查 [Self::can_auto_fill]。
    pub fn best_match(&self) -> Option<&Carrier> {
        self.candidates.first()
    }

    /// 仅在状态为 [MatchStatus::Exact] 时建议自动填写。
    pub fn can_auto_fill(&self) -> bool {
        self.status == MatchStatus::Exact
    }
}
