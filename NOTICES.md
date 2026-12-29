# Third-party notices

The original Hirsel source in `hirsel.ai/markdown` is licensed under the MIT license.
The package files `markdown.hirsel` and `render.hirsel` port and change algorithms and tables from
[`commonmark/commonmark.js`](https://github.com/commonmark/commonmark.js) (`898886961b49c1df1175666d03c3ac66c9cc9040`, BSD-2-Clause),
[`github/cmark-gfm`](https://github.com/github/cmark-gfm) (`27d942c8b0a62d192f616e5bf3578f4b6a89e180`, BSD-2-Clause), and
[`pulldown-cmark/pulldown-cmark`](https://github.com/pulldown-cmark/pulldown-cmark) (`0.13.0`, `f17d98ae9e7ef9c3be601fcb1c9fbd536d3cb873`, MIT).
Other rows below apply to test-only fixtures outside the published package.

| Component | Use | Where | Source | License |
|---|---|---|---|---|
| commonmark.js | Container matching, inline delimiter and bracket processing, HTML rendering rules | `markdown.hirsel`, `render.hirsel` | commonmark/commonmark.js `898886961b49c1df1175666d03c3ac66c9cc9040` | BSD-2-Clause (CommonMark) |
| cmark-gfm | Generated HTML entity names and values | `markdown.hirsel` | github/cmark-gfm `27d942c8b0a62d192f616e5bf3578f4b6a89e180` | BSD-2-Clause (CommonMark) |
| CommonMark specification | All 0.31.2 Markdown and expected HTML examples | `laws.hirsel` | commonmark/commonmark-spec `9103e341a973013013bb1a80e13567007c5cef6f` | CC-BY-SA-4.0 (CommonMark examples) |
| cmark | The 25 pathological test inputs and their expected output patterns | `pathological.hirsel` | commonmark/cmark 0.31.1 `bb3678d7a73cb02d35c8876ecd097072636200a8` `test/pathological_tests.py` | BSD-2-Clause (CommonMark) |
| cmark | The 23 regression examples | `upstream.hirsel` | commonmark/cmark 0.31.1 `bb3678d7a73cb02d35c8876ecd097072636200a8` `test/regression.txt` | BSD-2-Clause (CommonMark) |
| commonmark.js | The regression examples, without number 35, and pathological input shapes | `upstream.hirsel`, `pathological.hirsel` | commonmark/commonmark.js `898886961b49c1df1175666d03c3ac66c9cc9040` `test/regression.txt`, `test/test.js` | BSD-2-Clause (CommonMark) |
| markdown-it | Pathological input shapes | `pathological.hirsel` | markdown-it/markdown-it `eafcdc02e8ec3a3078164285a2e47d66465206c3` `test/markdown-it/pathological.test.mjs` | MIT |
| pulldown-cmark | Rules for tables, footnotes, task lists and strikethrough, HTML output of the `Gfm` dialect, expected HTML | `markdown.hirsel`, `render.hirsel`, `laws.hirsel` | pulldown-cmark/pulldown-cmark 0.13.0 `f17d98ae9e7ef9c3be601fcb1c9fbd536d3cb873` | MIT |
| html5lib-tests | The named character references and their scalars | `upstream.hirsel` | html5lib/html5lib-tests `c5495c539ca8a79c3c5107f5f14010bcff9a35d5` `tokenizer/namedEntities.test` | MIT |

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

## MIT (markdown-it)

Copyright (c) 2014 Vitaly Puzrin, Alex Kocharin.

Permission is hereby granted, free of charge, to any person
obtaining a copy of this software and associated documentation
files (the "Software"), to deal in the Software without
restriction, including without limitation the rights to use,
copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the
Software is furnished to do so, subject to the following
conditions:

The above copyright notice and this permission notice shall be
included in all copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND,
EXPRESS OR IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES
OF MERCHANTABILITY, FITNESS FOR A PARTICULAR PURPOSE AND
NONINFRINGEMENT. IN NO EVENT SHALL THE AUTHORS OR COPYRIGHT
HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER LIABILITY,
WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING
FROM, OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR
OTHER DEALINGS IN THE SOFTWARE.

## MIT (pulldown-cmark)

Copyright 2015 Google Inc. All rights reserved.

Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in
all copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN
THE SOFTWARE.

## MIT (html5lib-tests)

Copyright (c) 2006-2013 James Graham, Geoffrey Sneddon, and
other contributors

Permission is hereby granted, free of charge, to any person obtaining
a copy of this software and associated documentation files (the
"Software"), to deal in the Software without restriction, including
without limitation the rights to use, copy, modify, merge, publish,
distribute, sublicense, and/or sell copies of the Software, and to
permit persons to whom the Software is furnished to do so, subject to
the following conditions:

The above copyright notice and this permission notice shall be
included in all copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND,
EXPRESS OR IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF
MERCHANTABILITY, FITNESS FOR A PARTICULAR PURPOSE AND
NONINFRINGEMENT. IN NO EVENT SHALL THE AUTHORS OR COPYRIGHT HOLDERS BE
LIABLE FOR ANY CLAIM, DAMAGES OR OTHER LIABILITY, WHETHER IN AN ACTION
OF CONTRACT, TORT OR OTHERWISE, ARISING FROM, OUT OF OR IN CONNECTION
WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE SOFTWARE.
