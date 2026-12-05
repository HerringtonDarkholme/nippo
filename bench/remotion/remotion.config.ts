import {Config} from '@remotion/cli/config';

// Settings that render.sh does not pass on the command line.
Config.setVideoImageFormat('jpeg');
Config.setOverwriteOutput(true);
