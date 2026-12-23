# go.sh NAME...  renders s_NAME.py
cd $(dirname "$0"); B=~/.local/opt/blender-5.2.6-linux-x64/blender
for n in "$@"; do PYTHONPATH=$PWD timeout 170 $B -b --python-use-system-env --python-exit-code 1 --python s_$n.py > log_$n.txt 2>&1 || grep -E "Error|File \"" log_$n.txt | tail -4; [ -f out/${n}_raw.png ] && python3 post.py out/${n}_raw.png; done
