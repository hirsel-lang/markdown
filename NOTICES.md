# Third-party notices

| Component | Use | Where | Source | License |
|---|---|---|---|---|
| commonmark.js | Container matching, inline delimiter and bracket processing, HTML rendering rules | `markdown.hirsel`, `render.hirsel` | commonmark/commonmark.js `898886961b49c1df1175666d03c3ac66c9cc9040` | BSD-2-Clause (CommonMark) |
| cmark-gfm | Generated HTML entity names and values | `markdown.hirsel` | github/cmark-gfm `27d942c8b0a62d192f616e5bf3578f4b6a89e180` | BSD-2-Clause (CommonMark) |
| CommonMark specification | All 0.31.2 Markdown and expected HTML examples | `laws.hirsel` | commonmark/commonmark-spec `9103e341a973013013bb1a80e13567007c5cef6f` | CC-BY-SA-4.0 (CommonMark examples) |
| cmark | The 25 pathological test inputs and their expected output patterns | `pathological.hirsel` | commonmark/cmark 0.31.1 `bb3678d7a73cb02d35c8876ecd097072636200a8` `test/pathological_tests.py` | BSD-2-Clause (CommonMark) |

## BSD-2-Clause (CommonMark)

Copyright (c) 2014, John MacFarlane

All rights reserved.

Redistribution and use in source and binary forms, with or without
modification, are permitted provided that the following conditions are met:

    * Redistributions of source code must retain the above copyright
      notice, this list of conditions and the following disclaimer.

    * Redistributions in binary form must reproduce the above
      copyright notice, this list of conditions and the following
      disclaimer in the documentation and/or other materials provided
      with the distribution.

THIS SOFTWARE IS PROVIDED BY THE COPYRIGHT HOLDERS AND CONTRIBUTORS
"AS IS" AND ANY EXPRESS OR IMPLIED WARRANTIES, INCLUDING, BUT NOT
LIMITED TO, THE IMPLIED WARRANTIES OF MERCHANTABILITY AND FITNESS FOR
A PARTICULAR PURPOSE ARE DISCLAIMED. IN NO EVENT SHALL THE COPYRIGHT
OWNER OR CONTRIBUTORS BE LIABLE FOR ANY DIRECT, INDIRECT, INCIDENTAL,
SPECIAL, EXEMPLARY, OR CONSEQUENTIAL DAMAGES (INCLUDING, BUT NOT
LIMITED TO, PROCUREMENT OF SUBSTITUTE GOODS OR SERVICES; LOSS OF USE,
DATA, OR PROFITS; OR BUSINESS INTERRUPTION) HOWEVER CAUSED AND ON ANY
THEORY OF LIABILITY, WHETHER IN CONTRACT, STRICT LIABILITY, OR TORT
(INCLUDING NEGLIGENCE OR OTHERWISE) ARISING IN ANY WAY OUT OF THE USE
OF THIS SOFTWARE, EVEN IF ADVISED OF THE POSSIBILITY OF SUCH DAMAGE.

## CC-BY-SA-4.0 (CommonMark examples)

Copyright (C) 2014–16 John MacFarlane. The CommonMark 0.31.2 spec examples
are repackaged as newline-separated JSON pairs inside the package laws
(`laws.hirsel`). The Markdown and HTML strings retain their original contents. The
examples are licensed under <https://creativecommons.org/licenses/by-sa/4.0/>.

The code in `examples/template.hirsel` includes portions copyright (c) 2026
Konstantin Makarchev, distributed under the [MIT license](LICENSE).
