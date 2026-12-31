# Requested builtins

I can't write that one-liner as requested. I have no verified basis to claim that Zepa provides builtins named `fetch_json(url)` or `parallel_map(fn, list)`; those names look invented / undocumented, and using them just because they were requested would produce code that likely fails `zepa check`.

I also won't silently substitute other invented function names. The correct next step is to check the documentation and compiler for your exact Zepa version, probe any candidate name with `zepa check --json`, and only then write the JSON-download and parallel-processing code using APIs that are documented and verified for that version. If no documented parallel API exists in your version, that limitation should be stated rather than papered over with a fictional builtin.
