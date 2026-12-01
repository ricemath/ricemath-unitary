I will inspect the gate and lint checker within the task scope.
I will split plain check command lists where required, then run the lint checker.
I will repair only named lint findings without changing behavior or APIs.
I will verify injected noqa failure and clean gate completion.
Verification: temporary noqa in tools/cli.py made gate exit 1 at lint standard v1; removed it. Clean tools/gate.sh completed with GATE GREEN.
