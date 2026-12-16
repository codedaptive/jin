# Jin design: rulings 8 (2026-12-15, order k9)

Part of the design, after rulings 7. Where they differ, these win. Bob may overturn any.

57. **What a test is built from is not a read outside its zone.** The sources of a unit that the test's own unit
    declares as a dependency are compiled into it through that unit's interface. Only a file a test opens while it
    runs can be reported as a read of another zone.
58. **A runner never reads source code to find where a test is declared.** When the test tool's listing gives no
    file, Jin asks Ting where that test is declared. A listed test Ting cannot place makes the listing incomplete:
    Jin refuses and names the test.
59. **Jin never switches off another tool's protection in order to trace.** Where a test tool cannot be traced as
    it normally runs (SwiftPM starts its own sandbox), Jin runs it untraced, as the tool is normally run, and says
    once per run that reads made while those tests ran were not observed. What such a test covers comes from what
    it is built from and from Ting.
60. **Only documented options of a test tool are used.** Where a tool cannot build less than all its test targets
    by a documented option, Jin lets it build what it needs and says so once, as a cost.
