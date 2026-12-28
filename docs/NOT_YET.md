# EH3D-ISOCAM: not yet

Good ideas that are not in the current version. Writing them here keeps anybody from implementing them early or twice.

| Idea | Why not yet | Revisit when |
|---|---|---|
| The Voronoi strategy on by default | `voronoi` is off: the path along the middle of a gap has been tried on synthetic tracks only and has not been compared with the paths round the copper on a milled board | a person has milled a board with both and compared them |
| Arcs in the plots by default | `hpgl_arc_fit_tolerance_mm` is 0: the arcs of a plot (`AA`) are written when asked, but no program that reads plots of a Bungard machine has been tried with them | a program that reads plots has taken a plot with arcs |
| Arcs by default | `arc_fit_tolerance_mm` is 0 so that the programs stay as they were; no controller has run a program with arcs | a machine has run one and the tolerance is known |
| Stamped pads in the silkscreen | Only strokes and regions are engraved; a pad drawn with one stamp is left out and counted | a person says how a stamped mark should be engraved |
| The correction from reference points compared with a camera | The correction moves the paths and keeps the size of the tool offset; it has not been compared with measurements | the vision program of the suite measures marks on a board |
| Boards that were really milled | No board has been milled with these paths, so no tolerance has been confirmed | a person mills a board and measures it |
| Figures for the rules of the edge and of the solder mask | They are 0, which checks nothing: each maker has its own | the figures of a maker are given |
| The places of the mask findings on the laid out board | The two mask rules compare the files of the design, so their places are those of the files | a person needs them on the panel |
| The preview, the passes and the clearing of an area in the window | The window makes the paths, the checks and the report; the other commands stay on the command line | the window has been looked at on a screen |
