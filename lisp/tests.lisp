(let ((*features* (cons :atmaplot-test *features*)))
  (load (merge-pathnames "policy.lisp" *load-truename*)))

(defun response (request)
  (with-input-from-string (input request)
    (with-output-to-string (output)
      (run-policy input output))))

(defun check (description request expected)
  (let ((actual (string-right-trim '(#\Return #\Newline) (response request))))
    (unless (string= actual expected)
      (error "~A~%Expected ~A~%Got      ~A" description expected actual))))

(check "A curve hides behind the first legend even with both samples outside."
       "(1 :line ((((30 30 50 40)) ((10 35 90 35)))
                  (((30 45 50 55)) ((10 35 90 35)))))"
       "{\"choice\":1,\"scores\":[1000,0],\"conflicts\":[1,0]}")

(check "Touching a corner, tracing an edge and grazing within tolerance are ties."
       "(1 :line ((((10 10 20 20)) ((0 20 20 0)))
                  (((10 10 20 20)) ((10 30 10 0)))
                  (((10 10 20 20)) ((0 19.999999999 60 19.999999999)))))"
       "{\"choice\":0,\"scores\":[0,0,0],\"conflicts\":[0,0,0]}")

(check "A reversed diagonal and an isolated point both cover the legend."
       "(1 :line ((((1 1 3 3)) ((8 8 0 0) (2 2 2 2)))))"
       "{\"choice\":0,\"scores\":[2000],\"conflicts\":[2]}")

(check "A dense line has one obscured segment. Curve crossings are harmless."
       (with-output-to-string (out)
         (write-string "(1 :line ((((30 30 40 40)) (" out)
         (loop repeat 49999 do (write-string "(0 0 10 10)" out))
         (write-string "(0 1 40 35)))))" out))
       "{\"choice\":0,\"scores\":[1000],\"conflicts\":[1]}")

(check "Mechanism labels can touch. Positive overlap and clipping each count."
       "(1 :mechanism ((((0 0 8 8) (7 7 11 12) (95 65 101 70)) ())
                       (((0 0 8 8) (8 7 11 12) (95 65 100 70)) ())))"
       "{\"choice\":1,\"scores\":[2000,0],\"conflicts\":[2,0]}")

(check "An off-page leader and a leader crossing text each count once."
       "(1 :mechanism ((((20 20 30 30)) ((25 10 25 40) (0 71 -1 69)))))"
       "{\"choice\":0,\"scores\":[2000],\"conflicts\":[2]}")

(check "A longer flow route beats a crossing. Bends and node ports may touch."
       "(1 :flow ((((0 0 10 10)) ((10 5 20 5) (15 0 15 10)))
                  (((0 0 10 10)) ((10 5 30 5) (30 5 30 25)))))"
       "{\"choice\":1,\"scores\":[1020,40],\"conflicts\":[1,0]}")

(check "Length breaks flow ties without adding conflicts."
       "(1 :flow ((() ((1 1 7 9))) (() ((1 1 4 5))) (() ((1 1 1 6)))))"
       "{\"choice\":1,\"scores\":[10,5,5],\"conflicts\":[0,0,0]}")

(check "Reversed wires share a run even without a strict crossing."
       "(1 :flow ((() ((10 30 10 10) (10 20 10 40)))
                  (() ((10 30 10 10) (10 10 20 10)))))"
       "{\"choice\":1,\"scores\":[1040,30],\"conflicts\":[1,0]}")

(check "A connector on a border is clear. One through a node is blocked."
       "(1 :flow ((((10 10 20 20)) ((15 0 15 30)))
                  (((10 10 20 20)) ((10 0 10 30)))))"
       "{\"choice\":1,\"scores\":[1030,30],\"conflicts\":[1,0]}")

(check "Even the longest clear route beats one conflict."
       (with-output-to-string (out)
         (write-string "(1 :flow ((((0 0 2 2)) ((1 0 1 2))) (() (" out)
         (loop for y from 1 to 11 do (format out "(0 ~D 100 ~D)" y y))
         (write-string "))))" out))
       "{\"choice\":1,\"scores\":[1002,999],\"conflicts\":[1,0]}")

(dolist (request '("" "(1 :line ())" "(2 :line ((() ())))" "(1 :unknown ((() ())))"
                   "(1 :flow ((() ()))) ()" "(1 :flow ((() () ())))" "(1 :line ("
                   "(1 :line ((() ()))) ("
                   "(1 :line ((((1 1 2)) ())))" "(1 :line ((((1 1 1 2)) ())))"
                   "(1 :line ((() ((0 0 bad 1)))))" "(1 :line ((() ((0 0 \"1\" 1)))))"
                   "#.(list 1 :line '((() ())))" "(1 :line ((() #1=(#1#))))"))
  (handler-case (response request)
    (end-of-file () (error "SBCL treats an unhandled end of file as success."))
    (error () nil)
    (:no-error (output) (error "Accepted ~S and emitted ~S" request output))))

(format t "AtmaPlot policy tests passed.~%")
