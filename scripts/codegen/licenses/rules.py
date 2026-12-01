#!/usr/bin/env python3
# -*- coding: UTF-8 -*-

"""
人工维护的策略表
"""

#: `Apache-2.0 WITH LLVM-exception` 在 SPDX 里是一个整体
LLVM_EXCEPTION = "Apache-2.0 WITH LLVM-exception"

#: OR 表达式的选择顺序，优先选择靠前的
LICENSE_PREFERENCE: tuple[str, ...] = (
    "MIT",
    "Apache-2.0",
    "BSD-3-Clause",
    "BSD-2-Clause",
    "ISC",
    "Zlib",
    "MIT-0",
    "0BSD",
    "CC0-1.0",
    "Unlicense",
    "Unicode-3.0",
    "CDLA-Permissive-2.0",
    "BSL-1.0",
    "PSF-2.0",
    "BlueOak-1.0.0",
    "MPL-2.0",
    "bzip2-1.0.6",
)

#: 上游没在包内声明许可、但同一项目的 crate 已声明 MIT 的组件
LICENSE_OVERRIDES: dict[str, str] = {
    # `@fltsci/tauri-plugin-tracing` 的 npm 包既无 license 字段也无 LICENSE 文件，且是 restricted 发布；
    # 同版本 crate `tauri-plugin-tracing 0.3.4` 声明 MIT，README 徽章亦为 MIT，此处按照 MIT 覆盖
    "@fltsci/tauri-plugin-tracing": "MIT",
}

#: 许可正文的特征串，顺序即优先级
#: BSD-3 必须先于 BSD-2、MIT-0 必须先于 MIT、bzip2 必须先于 Zlib
SIGNATURES: tuple[tuple[tuple[str, ...], tuple[str, ...]], ...] = (
    # bzip2 的正文是 BSD 句式 + "libbzip2" 冠名，必须先于 BSD-2 命中
    (("bzip2-1.0.6",), ("libbzip2",)),
    ((LLVM_EXCEPTION, "Apache-2.0"), ("llvm exception",)),
    (("Apache-2.0",), ("apache license", "version 2.0")),
    (("MPL-2.0",), ("mozilla public license version 2.0",)),
    (("Unicode-3.0",), ("unicode license v3",)),
    (("Unicode-3.0",), ("unicode, inc. license agreement",)),
    (("CDLA-Permissive-2.0",), ("community data license agreement",)),
    (("BlueOak-1.0.0",), ("blue oak model license",)),
    (("BSL-1.0",), ("boost software license",)),
    (("PSF-2.0",), ("python software foundation license",)),
    (("CC0-1.0",), ("cc0 1.0 universal",)),
    (("Unlicense",), ("free and unencumbered software released into the public domain",)),
    (("MIT-0",), ("mit no attribution",)),
    (("BSD-3-Clause",), ("redistribution and use in source and binary forms", "neither the name")),
    (("BSD-2-Clause",), ("redistribution and use in source and binary forms",)),
    (("ISC",), ("permission to use, copy, modify, and/or distribute",)),
    (("MIT",), ("permission is hereby granted, free of charge",)),
    (("Zlib",), ("without any express or implied warranty",)),
)
