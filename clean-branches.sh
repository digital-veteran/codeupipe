#!/usr/bin/env bash
# Deletes the old branches of digital-veteran/codeupipe on GitHub.
# A branch is deleted only if it is still at the commit that was checked on 2026-12-30.
# Kept: main, dev, upstream-preview-3, replay-notes, upstream/bundle-1-..., upstream/pr-...
set -u
url=${1:-https://github.com/digital-veteran/codeupipe.git}
list=$(cat <<'LIST'
async-pipeline a4ef88b19df781c15226bc8b7fb8167c37f2e7a5
claude/rs-compiled-async-b91c07 5ddb672639ef19ce3d44710a8360c5947f9f54e8
compiled-state e7980d9a141d73838e28ea18cf85263d8d89caa5
docs/four-languages a44c817e83b6b628c87ec99c5fd868aaf9347061
docs/housekeeping 4da36e98144a7df99926d4f44ddde9e4acfe7e4b
feat/cpp 6e1cbd19bd598cb3560e3ba7101aeea0bf7e8595
feat/cpp-add e93c9ad94053bc59d0147644b1a0fe018210244e
feat/cpp-compiler 1046f51b8f7accd2672487d4d23ed0a30651a1ea
feat/cpp-linter a7335312ca8a675280f266f35fa94ff1cbc3d837
feat/cpp-runtime 4ad20de307d84c069a4870c0c49d926139a711c1
feat/go-compiler ca566934f706e77535b9d5fddc465abcd4f224bd
feat/go-compiler-upstream 126e5380b9705e75674e133b1bc68d5b14b07824
feat/key-predicate c1c23929735300e4ba2f0ac9d0b979891adf447f
feat/kotlin 521a6e60d0a57ec31a1196cbad4b6bfcd32ba0c8
feat/kotlin-add 2574b5ebe756e9d142a2e1236a706c7f78efa8cc
feat/kotlin-compiler 3d8393baf0cebbd9701bfc81b45a9b40458447fa
feat/kotlin-linter 1881477ca9da3db815f29aaa3c2764fa51f63899
feat/kotlin-runtime ec5daaa7073e4369b16b46983915198205b4e9dc
feat/python-compiler 7c32185a1c4025e927c72d30085a513d8e34de0b
feat/rehearsal-fixes 137ca8cc1aef474b4ff1ce5dc28fd6b8c7dcca30
feat/rust-async f5090c6a284e0b25a05f7e798e17f8d03c1400f4
feat/rust-compiler 595861074c06b682e8fe312c6f9f7f98c228ec51
feat/rust-compiler-async 40a3f997e36c6411fcee49cc9c8f542f7085a4cf
feat/rust-compiler-conformance 0b27c1a572baf24b5dbe5996b3debdbc1c29472d
feat/rust-compiler-parity c8ea492292cc5eac154be330e031c98285945817
feat/swift 5b4a817c45578315c0123165a969db1886fff2ad
feat/swift-add-command a427ffadb8cd51126f28ab618d5ea62fecacc89d
feat/swift-compiler 9576b35b028c3c20c7b84081f43b2222728bc891
feat/swift-lint f9bf4f255eb49beb2c44cdfdcfa26e797adeb2c8
feat/swift-runtime d221f1d6ef4010140c64b4bcefd8f05d9a895226
feat/typescript-compiler 03639f30349d5e038228e003042e7297935975d6
feat/typescript-state-hooks ef448d456f00bf1c690494376bab780cd46d7aff
fix/add-faults 2d7bb0b2404c6f1ba68be9e046fb2dc0cdcf036c
fix/add-faults-dev 51c2f87fea3e6570272bb2faec4a4bf0cd5b5f95
fix/compiler-payload-ops 4db63542c6251f9d82874bcb36ca854dcd196c5e
fix/predicate-answers cecad99db80fd0c16122d6a6dd29018bc58eb8a0
fix/refuse-async-predicates deb16ceb3580dfa8fcac38fc3bfacbd0c320215c
fix/windows-support a480fd5732a8cf1675d20102364a421c46e7895a
gate-run-async 1428845695d3afe7b0deb46e86ba17c0edb1aa10
nested-pipelines 102123dd9ee8f2bb94a1117c97bc4bcbc58b4f63
parity-gate 1e5873d458b2b7f44afea3ce217d2099573b70a2
refactor/single-pipeline 4917ab82d72e5b9a66bdc66649b7ceb26fa7b567
remove-step-contracts c8675e86812dbefc9c361261064d291a4efda8d8
replay/cpp-add c526e3f3f1276b0c34fe22d951570a867b4fb8af
replay/cpp-compiler fa046b82f24d6ddd86543680f2e924bfe0e53bcb
replay/cpp-linter ba487e9acddc8f8a6c15a2b77dc715973e68750a
replay/cpp-runtime bf34289aa36d1a19b88c1765b00e62b938d6e36c
replay/docs 7c68e59cbf1cfe02fa2e57418c0c4d3421e4a9c6
replay/examples 7a1645871517bbc761562f0cef5bc4eb6455d3f9
replay/go-compiler 07e3a369706827bc21539cc0ae9739f6c842e32f
replay/key-predicate 2c6d325f14e1971fb233a033cef4a046f512a22b
replay/kotlin-add d8efe9f045035cd6a26e5fc6dc91e9b7173600f0
replay/kotlin-compiler b01c6215e79b04d1f761d9580aeea49380fb7b38
replay/kotlin-linter 4cb19976193b4cd2f45b94cc76ff2a1c04eff8c8
replay/kotlin-runtime 74fa02fbdf13fe15ba0231776e46f5dfd94082f1
replay/python-compiler-async 7e41d52a387eb38f8ed2802a33c15bd55503099d
replay/refuse-async-predicates 4e5eea8ad15aff99ddab19e148db31ced3803066
replay/rust-async b73271d10f07bfd4b362a9dd7b50f59987b8b73e
replay/rust-compiler 56d3bb6d9e3e21978f4aa6f5fc49069148fbee6e
replay/rust-compiler-async 38eb1e8104c6c608d6af17954f6f43fbccf36565
replay/swift-add 15ffe04e8f6502c57f8c8db9bf5761d0b479fc7a
replay/swift-compiler 0d7af73381e7a3803d4e076d4a45d4f6c0e17c4e
replay/swift-linter f103a946b52c904580a42cb3ab0a10714d0d6c1e
replay/swift-runtime e83da8d0f96c718339abfef9394ac25739be2bbf
replay/typescript-compiler bb5883d61f3700ebb1ba4a23df363574d479a7de
replay/windows 14680b5e2614412cc2f610295b72e4e5453279f4
replay3/add-faults 8fb641bdbada023b6320a5e21255c098a8fb5de8
replay3/cpp-add 4f64ba1dbdc737437ef52fb4b1fb74a79547610f
replay3/cpp-compiler 3b4a4f2c49b2ca727a3a7cdccf5b6577fbd156de
replay3/cpp-linter 5c50d88c5acf98056a31ec10c68ec373114b6b90
replay3/cpp-runtime b701db5752d964d9f699b9da128e6a46234e0234
replay3/docs 51a9ddb95861ae4265b78d610a9e4a35c450239a
replay3/examples e085d6457a65c344b4c6e213e5008555377e7dac
replay3/go-compiler a12aacc0baaa8fda4ac585f61faa4067f569f2dd
replay3/key-predicate 9f8d5a8f5f8d5603ee58e849dc7e5e8bccaa706d
replay3/kotlin-add 827bda9fc3f359aec291c264f8234a73346b68b5
replay3/kotlin-compiler 9665fa14cf256f83fe1fa6fcd0c001f8958ae49d
replay3/kotlin-linter eb23d9f896224e4a0460c6f5c19398f70809d902
replay3/kotlin-runtime 0cf6754222dcd3b728c7a24338fde32a436ef640
replay3/python-compiler-async 4baeac03d2b200240841bed2176c76724383affe
replay3/refuse-async-predicates 1ec72f198ea3786960007cd54fb393e7b218e8ea
replay3/rust-async d154c8ee5205b38c35fd520d9925b63573e92aa1
replay3/rust-compiler 862b12876ad3eb3d3c4732dd270495323f5748df
replay3/rust-compiler-async d35709a8ba5b222e88a5a19bf968c29f89d1302e
replay3/swift-add edbb195e621154fae3b23dd4a638093c8adc8dd9
replay3/swift-compiler b2ba64893d0bcad9116dbc3d2f1e42ee325098b4
replay3/swift-linter 928fbab38168d35a357de64c329cda107219c11c
replay3/swift-runtime e3c58a20b2461a68e886944679047924276b7f73
replay3/typescript-compiler 9f72acec4b76d5e5b451715e687555f52a3a76a6
replay3/windows 70287a47ba2f50858254cd988b1169ad0b4f4eed
rust-run-async dde31a85e3cd1869307ab63cf7e6875713472ef0
test/async-refusal-case 45e8eea29f117102f0413734d97de32c4003798c
test/pricing-examples 28bef25bb058a92e306fe5328a1a061f6aa00f4a
upstream-preview 845f598ff57066050575d1ad0bffc9592d7a93d0
upstream-preview-2 757d8ba2d3582f814bde56ddc896250a973c01b9
upstream-preview-rehearsal 845f598ff57066050575d1ad0bffc9592d7a93d0
LIST
)
tmp=$(mktemp -d); trap 'rm -rf "$tmp"' EXIT; git init -q "$tmp"; cd "$tmp" || exit 1
remote=$(git ls-remote --heads "$url") || exit 1
args=()
while read -r branch commit; do
  now=$(awk -v r="refs/heads/$branch" '$2==r{print $1}' <<<"$remote")
  if [ -z "$now" ]; then continue
  elif [ "$now" != "$commit" ]; then echo "KEEP    $branch (it has changed since the check)"
  else echo "delete  $branch"; args+=("--force-with-lease=$branch:$commit" ":refs/heads/$branch"); fi
done <<<"$list"
[ ${#args[@]} -eq 0 ] && { echo "Nothing to delete."; exit 0; }
printf 'Delete these %s branches from %s? Type yes: ' $(( ${#args[@]} / 2 )) "$url"
read -r answer; [ "$answer" = yes ] || { echo "Nothing was deleted."; exit 0; }
leases=(); refs=()
for a in "${args[@]}"; do case $a in --*) leases+=("$a");; *) refs+=("$a");; esac; done
git push "${leases[@]}" "$url" "${refs[@]}"
